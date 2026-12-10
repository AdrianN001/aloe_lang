use crate::{object::panic_obj::PanicObj, terminal::handler::TerminalHandler};

pub fn handle_panic_signal(panic: PanicObj) {
    TerminalHandler::writeln(&panic.inspect());
}
