use crate::{
    object::{ObjectRef, future::task::TaskRef},
    terminal::handler::TerminalHandler,
};

pub fn handle_unexpected_yield(task_ref: TaskRef) {
    TerminalHandler::write_error(&format!(
        "Unexpected yield occurred for the given task. Got: {:?}",
        task_ref
    ));
}

pub fn handle_unexpected_propagation(object_ref: ObjectRef) {
    TerminalHandler::write_error(&format!(
        "Unexpected propagation occurred for the given object. Got: {:?}",
        object_ref
    ));
}

pub fn handle_unexpected_return(object_ref: ObjectRef) {
    TerminalHandler::write_error(&format!(
        "Unexpected return occurred for the given object. Got: {:?}",
        object_ref
    ));
}

pub fn handle_unexpected_break(object_ref: ObjectRef) {
    TerminalHandler::write_error(&format!(
        "Unexpected break occurred for the given object. Got: {:?}",
        object_ref
    ));
}

pub fn handle_unexpected_continue() {
    TerminalHandler::write_error("Unexpected continue occurred for the given object.");
}
