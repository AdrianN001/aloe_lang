use crate::{module::module_error::ModuleError, terminal::handler::TerminalHandler};

pub fn handle_module_load_error_signal(module_load_error: ModuleError) {
    TerminalHandler::write(&module_load_error.to_string());
}
