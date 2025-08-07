
use rocket::http::Method;
use rocket_cors::{
    AllowedHeaders, AllowedOrigins, Cors, CorsOptions
};

pub fn make_cors() -> Cors {
    // // Define allowed origins (use AllowedOrigins::all() for development only!)
    // let allowed_origins = AllowedOrigins::some_exact(&[
    //     "http://localhost:3000",  // Your frontend URL
    //     "https://your-production-domain.com",
    // ]);

    // You can also allow all origins (not recommended for production):
    let allowed_origins = AllowedOrigins::all();

    CorsOptions {
        allowed_origins,
        allowed_methods: vec![Method::Get, Method::Post, Method::Options]
            .into_iter()
            .map(From::from)
            .collect(),
        allowed_headers: AllowedHeaders::some(&[
            "Authorization",
            "Accept",
            "Content-Type",
        ]),
        allow_credentials: true,
        ..Default::default()
    }
    .to_cors()
    .expect("CORS configuration failed")
}