use std::fs;

use crate::{builder::build, resource_resolver::resolve_resources};

pub mod builder;
pub mod ext;
pub mod html;
pub mod resource_resolver;

pub fn wrap_html_with_base(s: &str) -> String {
    format!(
        r##"
    <!DOCTYPE html>
<html lang="en">
<head>
	<meta charset="UTF-8">
	<meta name="viewport" content="width=device-width, initial-scale=1.0">
	<title>Document</title>
    <link rel="stylesheet" href="style.css">
    <meta name="csrf-token" content="IpnevSl5b-5qlw91HdrIe6wiBVN2uH9vRsD9vF4JCYgVmQHNlEEXso3M8hx2RiqRunM8dfPCjw9tfpQ6pDvbJQ">
</head>
<body>
{s}
</body>
</html>
    "##
    )
}
pub fn write_output(html: &str, css: &str) {
    let _ = std::fs::create_dir("output");
    std::fs::write("output/index.html", &wrap_html_with_base(html)).unwrap();
    std::fs::write("output/ao3.html", html).unwrap();
    std::fs::write("output/style.css", css).unwrap();
}

fn main() {
    let (html, css) = build();
    {
        let (html, css) = resolve_resources((&html, &css), |path| format!("../res/{}", path));
        write_output(&html, &css);
    }
}
