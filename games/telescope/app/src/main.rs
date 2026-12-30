fn main() -> std::process::ExitCode {
    das_desktop::run::<telescope_client::TelescopeView, telescope_server::TelescopeRules>("telescope")
}
