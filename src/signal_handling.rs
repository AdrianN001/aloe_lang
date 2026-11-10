mod generic_error;
mod module_load_error;
mod panic;
mod syntax_error;
mod unexpected;

use crate::{
    object::panic_obj::RuntimeSignal,
    signal_handling::{
        generic_error::handle_generic_error_signal,
        module_load_error::handle_module_load_error_signal,
        panic::handle_panic_signal,
        syntax_error::handle_syntax_error_signal,
        unexpected::{
            handle_unexpected_break, handle_unexpected_continue, handle_unexpected_propagation,
            handle_unexpected_return, handle_unexpected_yield,
        },
    },
};

pub fn handle_signal(signal_res: Result<(), RuntimeSignal>) {
    let _signal = match signal_res {
        Ok(_) => return,
        Err(sig) => sig,
    };

    match _signal {
        RuntimeSignal::Panic(panic) => handle_panic_signal(panic),
        RuntimeSignal::SyntaxError(syntax_error) => handle_syntax_error_signal(syntax_error),
        RuntimeSignal::ModuleLoadError(module_load_error) => {
            handle_module_load_error_signal(module_load_error)
        }
        RuntimeSignal::GenericError(generic_error) => handle_generic_error_signal(generic_error),

        // unexpected signals
        RuntimeSignal::Yield(task_ref) => handle_unexpected_yield(task_ref),
        RuntimeSignal::Propagation(propagated_obj) => handle_unexpected_propagation(propagated_obj),
        RuntimeSignal::Return(return_obj) => handle_unexpected_return(return_obj),
        RuntimeSignal::Break(break_obj) => handle_unexpected_break(break_obj),
        RuntimeSignal::Continue => handle_unexpected_continue(),
    }
}
