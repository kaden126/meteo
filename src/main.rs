use dioxus::prelude::*;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
// const HEADER_SVG: Asset = asset!("/assets/header.svg");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

enum Page {
    Daily,
    Hourly,
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let page = use_signal(move || Page::Hourly);

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }

        div { class: "min-h-screen bg-blue-100 items-center justify-center",
            div { Home {} }
            div { class: "flex text-4xl mt-4 mb-4 text-bold text-blue-500 items-center justify-center",
                button {
                    class: "mr-4",
                    onclick: move |_| page.clone().set(Page::Hourly),
                    em { "Hourly" }
                }
                button { onclick: move |_| page.clone().set(Page::Daily),
                    em { "Daily" }
                }
            }
            div {
                match &*page.clone().read() {
                    Page::Hourly => {
                        rsx! {
                            Hourly {}
                        }
                    }
                    Page::Daily => {
                        rsx! {
                            Daily {}
                        }
                    }
                }
            }
        }
    }
}

/// Home page
#[component]
fn Home() -> Element {
    rsx! {
        div {
            div { class: "flex text-4xl text-center justify-center font-bold text-blue-600 mb-4",
                h1 { "Welcome to meteo!" }
            }
            div { class: "flex text-1xl text-center justify-center text-gray-600",
                p { "⛈️ Your one stop weather shop ⛈️" }
            }
        }
    }
}

#[component]
fn Hourly() -> Element {
    let signal = use_resource(move || async move { weather_or_not::fetch_weather().await });

    match &*signal.clone().read() {
        Some(Ok(data)) => {
            let periods = &data.hourly.properties.periods;

            rsx! {
                for period in periods {
                    div {
                        div { class: "flex",
                            img { class: "ml-1 mr-1", src: "{period.icon}" }
                            h2 { class: "text-2xl text-blue-400 font-bold mt-3",
                                "{period.start_time.date_naive()} ~ {period.start_time.time()}"
                            }
                        }
                        div { class: "text-1xl text-gray-600 ml-1 mb-4",
                            p { "Conditions: {period.short_forecast}" }
                            p {
                                match period.temperature {
                                    ..0.0 => "🧊 ",
                                    0.0..32.0 => "🥶 ",
                                    32.0..50.00 => "🧥 ",
                                    50.0..80.00 => "🤩 ",
                                    80.0..100.0 => "🥵 ",
                                    100.0.. => "🔥 ",
                                    _ => "",
                                }
                                "Temperature: {period.temperature}°{period.temperature_unit}"
                            }
                            p {
                                match period.probability_of_precipitation.value {
                                    ..1.0 => "🌵 ",
                                    1.0..40.0 => "💧 ",
                                    40.0..80.0 => "☔️ ",
                                    80.0.. => "🌧️ ",
                                    _ => "",
                                }
                                "Precipitation: {period.probability_of_precipitation.value}%"
                            }
                            p { "Wind speed: {period.wind_speed}" }
                            if let Some(humidity) = &period.relative_humidity {
                                p { "Humidity: {humidity.value}" }
                            }
                            if let Some(dew) = &period.dewpoint {
                                p { "Dew point: {dew.value}" }
                            }
                        }
                    }
                }
            }
        }
        Some(Err(error)) => rsx! {
            div {
                h2 { class: "text-2xl text-red-400 font-bold mb-4 text-center justify-center",
                    "ERROR"
                }
                p { class: "text-1xl text-gray-600", "Error fetching data: {error}" }
            }
        },
        None => rsx! {
            div {
                p { class: "text-1xl text-gray-600 text-center justify-center",
                    em { "Fetching the latest weather data... ⏳" }
                }
            }
        },
    }
}

#[component]
fn Daily() -> Element {
    let signal = use_resource(move || async move { weather_or_not::fetch_weather().await });

    match &*signal.clone().read() {
        Some(Ok(data)) => {
            let periods = &data.daily.properties.periods;

            rsx! {
                for period in periods {
                    div {
                        div { class: "flex",
                            img { class: "ml-1 mr-1", src: "{period.icon}" }
                            h2 { class: "text-2xl text-blue-400 font-bold mt-6",
                                "{period.start_time.date_naive()}"

                                if period.is_daytime {
                                    " (day)"
                                } else {
                                    " (night)"
                                }
                            }
                        }
                        div { class: "text-1xl text-gray-600 ml-1 mb-4",
                            p { class: "mb-4 mt-4", "{period.detailed_forecast}" }
                            p { "Conditions: {period.short_forecast}" }
                            p {
                                match period.temperature {
                                    ..0.0 => "🧊 ",
                                    0.0..32.0 => "🥶 ",
                                    32.0..50.00 => "🧥 ",
                                    50.0..80.00 => "🤩 ",
                                    80.0..100.0 => "🥵 ",
                                    100.0.. => "🔥 ",
                                    _ => "",
                                }
                                "Temperature: {period.temperature}°{period.temperature_unit}"
                            }
                            p {
                                match period.probability_of_precipitation.value {
                                    ..1.0 => "🌵 ",
                                    1.0..40.0 => "💧 ",
                                    40.0..80.0 => "☔️ ",
                                    80.0.. => "🌧️ ",
                                    _ => "",
                                }
                                "Precipitation: {period.probability_of_precipitation.value}%"
                            }
                            p { "Wind speed: {period.wind_speed}" }
                            if let Some(humidity) = &period.relative_humidity {
                                p { "Humidity: {humidity.value}" }
                            }
                            if let Some(dew) = &period.dewpoint {
                                p { "Dew point: {dew.value}" }
                            }
                        }
                    }
                }
            }
        }
        Some(Err(error)) => rsx! {
            div {
                h2 { class: "text-2xl text-red-400 font-bold mb-4 text-center justify-center",
                    "ERROR"
                }
                p { class: "text-1xl text-gray-600", "Error fetching data: {error}" }
            }
        },
        None => rsx! {
            div {
                p { class: "text-1xl text-gray-600 text-center justify-center",
                    em { "Fetching the latest weather data... ⏳" }
                }
            }
        },
    }
}
