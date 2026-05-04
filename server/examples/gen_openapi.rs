//
// Generates swagger/openapi.json for further testing of SmarterTV REST API from Swagger UI
//
// cargo r --example gen_openapi
//

use utoipa::OpenApi;

fn main() {
    let doc = smartertv::openapi::ApiDoc::openapi();
    let json = serde_json::to_string_pretty(&doc).unwrap();
    std::fs::write("swagger/openapi.json", json).unwrap();

    println!("swagger/openapi.json is generated");
}
