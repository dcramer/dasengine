fn main() -> std::process::ExitCode {
    das_desktop::run::<telescope_client::TelescopeView, telescope_server::TelescopeRules>(
        &das_desktop::Config { name: "telescope", page: include_str!("../../client/page/page.html") },
    )
}
