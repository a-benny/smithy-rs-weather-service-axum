use aws_smithy_types::DateTime;
use axum::http::{Request, Response};
use bytes::Bytes;
use http_body_util::combinators::UnsyncBoxBody;
use std::{convert::Infallible, time::SystemTime};
use tower::Service;
use weather_server::{error, input, model, output, server::body::BoxBody, Weather, WeatherConfig};

type SmithyRequestBody = UnsyncBoxBody<Bytes, Infallible>;

struct CityData {
    id: &'static str,
    name: &'static str,
    latitude: f32,
    longitude: f32,
    chance_of_rain: f32,
}

const CITIES: &[CityData] = &[
    CityData {
        id: "Seattle",
        name: "Seattle",
        latitude: 47.6062,
        longitude: -122.3321,
        chance_of_rain: 0.72,
    },
    CityData {
        id: "Phoenix",
        name: "Phoenix",
        latitude: 33.4484,
        longitude: -112.074,
        chance_of_rain: 0.05,
    },
    CityData {
        id: "Chicago",
        name: "Chicago",
        latitude: 41.8781,
        longitude: -87.6298,
        chance_of_rain: 0.34,
    },
];

pub fn service() -> impl Service<
    Request<SmithyRequestBody>,
    Response = Response<BoxBody>,
    Error = Infallible,
    Future: Send + 'static,
> + Clone
       + Send
       + 'static {
    let config = WeatherConfig::builder().build();
    Weather::builder(config)
        .get_city(get_city)
        .get_current_time(get_current_time)
        .get_forecast(get_forecast)
        .list_cities(list_cities)
        .build()
        .expect("all Smithy operations are registered")
}

async fn get_city(
    input: input::GetCityInput,
) -> Result<output::GetCityOutput, error::GetCityError> {
    let Some(city) = find_city(input.city_id()) else {
        return Err(error::NoSuchResource {
            resource_type: "City".to_string(),
        }
        .into());
    };

    Ok(output::GetCityOutput {
        resource_type: Some("City".to_string()),
        name: city.name.to_string(),
        coordinates: coordinates(city),
    })
}

async fn get_current_time(_input: input::GetCurrentTimeInput) -> output::GetCurrentTimeOutput {
    output::GetCurrentTimeOutput {
        time: DateTime::from(SystemTime::now()),
    }
}

async fn get_forecast(
    input: input::GetForecastInput,
) -> Result<output::GetForecastOutput, error::GetForecastError> {
    Ok(output::GetForecastOutput {
        resource_type: Some("Forecast".to_string()),
        chance_of_rain: find_city(input.city_id()).map(|city| city.chance_of_rain),
    })
}

async fn list_cities(input: input::ListCitiesInput) -> output::ListCitiesOutput {
    let start = input
        .next_token()
        .and_then(|token| token.parse::<usize>().ok())
        .unwrap_or(0)
        .min(CITIES.len());
    let page_size = input.page_size().unwrap_or(CITIES.len() as i32).max(1) as usize;
    let end = start.saturating_add(page_size).min(CITIES.len());
    let next_token = (end < CITIES.len()).then(|| end.to_string());
    let items = CITIES[start..end]
        .iter()
        .map(|city| model::CitySummary {
            city_id: city.id.to_string(),
            name: city.name.to_string(),
        })
        .collect();

    output::ListCitiesOutput { next_token, items }
}

fn find_city(city_id: &str) -> Option<&'static CityData> {
    CITIES
        .iter()
        .find(|city| city.id.eq_ignore_ascii_case(city_id))
}

fn coordinates(city: &CityData) -> model::CityCoordinates {
    model::CityCoordinates {
        latitude: city.latitude,
        longitude: city.longitude,
    }
}
