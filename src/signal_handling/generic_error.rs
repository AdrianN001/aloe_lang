use crate::terminal::handler::TerminalHandler;

pub fn handle_generic_error_signal(generic_error: Box<dyn std::error::Error>) {
    TerminalHandler::writeln(&generic_error.to_string());
}
