use anyhow::Context;
use weather_client::operation::get_city::GetCityError;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let endpoint =
        std::env::var("WEATHER_ENDPOINT").unwrap_or_else(|_| "http://127.0.0.1:3000".to_string());

    let config = weather_client::Config::builder()
        .endpoint_url(endpoint)
        .behavior_version_latest()
        .build();
    let client = weather_client::Client::from_conf(config);

    let cities = client
        .list_cities()
        .page_size(2)
        .send()
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))
        .context("list cities request failed")?;

    for city in cities.items() {
        println!("city: {} ({})", city.name(), city.city_id());
    }
    let next_token = cities
        .next_token()
        .context("expected first city page to include nextToken")?
        .to_string();
    println!("next token: {next_token}");

    let next_page = client
        .list_cities()
        .page_size(2)
        .next_token(next_token)
        .send()
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))
        .context("list cities next page request failed")?;
    anyhow::ensure!(
        !next_page.items().is_empty(),
        "expected nextToken request to return at least one city"
    );
    for city in next_page.items() {
        println!("next page city: {} ({})", city.name(), city.city_id());
    }

    let city_id = cities
        .items()
        .first()
        .map(|city| city.city_id().to_string())
        .unwrap_or_else(|| "Seattle".to_string());

    let city = client
        .get_city()
        .city_id(city_id.clone())
        .send()
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))
        .context("get city request failed")?;

    println!(
        "{} coordinates: {}, {}",
        city.name(),
        city.coordinates().latitude(),
        city.coordinates().longitude()
    );

    let forecast = client
        .get_forecast()
        .city_id(city_id)
        .send()
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))
        .context("get forecast request failed")?;

    println!(
        "chance of rain: {}",
        forecast.chance_of_rain().unwrap_or_default()
    );

    let current_time = client
        .get_current_time()
        .send()
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))
        .context("get current time request failed")?;

    println!("current time: {:?}", current_time.time());

    expect_unknown_city_error(&client).await?;
    expect_invalid_city_error(&client).await?;

    Ok(())
}

async fn expect_unknown_city_error(client: &weather_client::Client) -> anyhow::Result<()> {
    let error = client
        .get_city()
        .city_id("Atlantis")
        .send()
        .await
        .expect_err("unknown city should fail");
    let service_error = error
        .as_service_error()
        .context("unknown city should return a modeled service error")?;
    anyhow::ensure!(
        service_error.is_no_such_resource(),
        "expected NoSuchResource, got {service_error:?}"
    );
    if let GetCityError::NoSuchResource(error) = service_error {
        anyhow::ensure!(
            error.resource_type() == "City",
            "expected missing resource type City, got {}",
            error.resource_type()
        );
    }
    println!("unknown city returned NoSuchResource");
    Ok(())
}

async fn expect_invalid_city_error(client: &weather_client::Client) -> anyhow::Result<()> {
    let error = client
        .get_city()
        .city_id("Seattle!")
        .send()
        .await
        .expect_err("invalid city ID should fail validation");
    let service_error = error
        .as_service_error()
        .context("invalid city ID should return a service validation error")?;
    anyhow::ensure!(
        service_error.meta().code() == Some("ValidationException"),
        "expected ValidationException for invalid city ID, got {service_error:?}"
    );
    println!("invalid city ID failed validation");
    Ok(())
}
