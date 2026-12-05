//
// Generates swagger/openapi.json for further testing of SmarterTV REST API from Swagger UI
//
// cargo r --example gen_openapi
//

use utoipa::OpenApi;

fn main() {
    let tgt = "../common/swagger/openapi.json";
    let doc = smartertv::openapi::ApiDoc::openapi();
    let json = serde_json::to_string_pretty(&doc).unwrap();
    std::fs::write(tgt, json).unwrap();

    println!("OpenAPI {tgt} file is generated");
}
