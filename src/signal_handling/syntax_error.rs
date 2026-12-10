use crate::{
    ast::syntax_error_report::syntax_error::SyntaxError, terminal::handler::TerminalHandler,
};

pub fn handle_syntax_error_signal(syntax_error: SyntaxError) {
    TerminalHandler::writeln(&syntax_error.to_string());
}
