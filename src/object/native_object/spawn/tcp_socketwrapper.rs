use crate::object::{
    Object, ObjectRef,
    error::panic_type::PanicType,
    native_object::{NativeObject, network::TCPSocketWrapper, spawn::Spawnable},
    new_objectref,
    panic_obj::{PanicObj, RuntimeSignal},
    state::StateRef,
};

impl Spawnable for TCPSocketWrapper {
    /*
       expected args:
       0: address (str)
       1: port (int)
       2: optional timeout as milliseconds (int)
    */
    fn spawn(args: &[ObjectRef], state: StateRef) -> Result<ObjectRef, RuntimeSignal> {
        if args.len() < 2 {
            return Err(RuntimeSignal::Panic(PanicObj::new(
                PanicType::WrongArgumentCount,
                format!(
                    "unexpected number of parameter for __tcp_connect(). Expected: 2-3, got: '{}'",
                    args.len()
                ),
                state,
            )));
        }

        let addr = match &*args[0].borrow() {
            Object::String(str_obj) => str_obj.value.to_string(),
            other_type => {
                return Err(RuntimeSignal::Panic(PanicObj::new(
                    PanicType::WrongArgumentType,
                    format!(
                        "unexpected parameter type for __tcp_connect() address parameter. Expected: 'str', got: '{}'",
                        other_type.get_type()
                    ),
                    state,
                )));
            }
        };

        let port = match &*args[1].borrow() {
            Object::Int(int_obj) => int_obj.value,
            other_type => {
                return Err(RuntimeSignal::Panic(PanicObj::new(
                    PanicType::WrongArgumentType,
                    format!(
                        "unexpected parameter type for __tcp_connect() port parameter. Expected: 'int', got: '{}'",
                        other_type.get_type()
                    ),
                    state,
                )));
            }
        };

        let port_as_u16 = match u16::try_from(port) {
            Ok(port_u16) => port_u16,
            Err(_) => {
                return Err(RuntimeSignal::Panic(PanicObj::new(
                    PanicType::WrongArgumentType,
                    format!(
                        "port number out of range for __tcp_connect(). Expected: 0-65535, got: '{}'",
                        port
                    ),
                    state,
                )));
            }
        };

        let timeout = if args.len() > 2 {
            match &*args[2].borrow() {
                Object::Int(int_obj) => Some(int_obj.value),
                other_type => {
                    return Err(RuntimeSignal::Panic(PanicObj::new(
                        PanicType::WrongArgumentType,
                        format!(
                            "unexpected parameter type for __tcp_connect() timeout parameter. Expected: 'int', got: '{}'",
                            other_type.get_type()
                        ),
                        state,
                    )));
                }
            }
        } else {
            None
        };

        let wrapper = if timeout == None {
            match TCPSocketWrapper::new_with_connect(addr, port_as_u16, state) {
                Ok(wrapper) => wrapper,
                Err(err_obj) => return Ok(err_obj.clone()),
            }
        } else {
            match TCPSocketWrapper::new_with_connect_timeout(
                addr,
                port_as_u16,
                std::time::Duration::from_millis(timeout.unwrap() as u64),
                state,
            ) {
                Ok(wrapper) => wrapper,
                Err(err_obj) => return Ok(err_obj.clone()),
            }
        };

        Ok(new_objectref(Object::Native(Box::new(
            NativeObject::TCPSocket(wrapper),
        ))))
    }
}
