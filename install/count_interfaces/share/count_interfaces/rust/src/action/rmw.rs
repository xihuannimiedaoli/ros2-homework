
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};


#[link(name = "count_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__count_interfaces__action__CountUp_Goal() -> *const std::ffi::c_void;
}

#[link(name = "count_interfaces__rosidl_generator_c")]
extern "C" {
    fn count_interfaces__action__CountUp_Goal__init(msg: *mut CountUp_Goal) -> bool;
    fn count_interfaces__action__CountUp_Goal__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CountUp_Goal>, size: usize) -> bool;
    fn count_interfaces__action__CountUp_Goal__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CountUp_Goal>);
    fn count_interfaces__action__CountUp_Goal__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CountUp_Goal>, out_seq: *mut rosidl_runtime_rs::Sequence<CountUp_Goal>) -> bool;
}

// Corresponds to count_interfaces__action__CountUp_Goal
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CountUp_Goal {

    // This member is not documented.
    #[allow(missing_docs)]
    pub target: i32,

}



impl Default for CountUp_Goal {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !count_interfaces__action__CountUp_Goal__init(&mut msg as *mut _) {
        panic!("Call to count_interfaces__action__CountUp_Goal__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CountUp_Goal {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_Goal__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_Goal__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_Goal__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CountUp_Goal {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CountUp_Goal where Self: Sized {
  const TYPE_NAME: &'static str = "count_interfaces/action/CountUp_Goal";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__count_interfaces__action__CountUp_Goal() }
  }
}


#[link(name = "count_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__count_interfaces__action__CountUp_Result() -> *const std::ffi::c_void;
}

#[link(name = "count_interfaces__rosidl_generator_c")]
extern "C" {
    fn count_interfaces__action__CountUp_Result__init(msg: *mut CountUp_Result) -> bool;
    fn count_interfaces__action__CountUp_Result__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CountUp_Result>, size: usize) -> bool;
    fn count_interfaces__action__CountUp_Result__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CountUp_Result>);
    fn count_interfaces__action__CountUp_Result__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CountUp_Result>, out_seq: *mut rosidl_runtime_rs::Sequence<CountUp_Result>) -> bool;
}

// Corresponds to count_interfaces__action__CountUp_Result
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CountUp_Result {

    // This member is not documented.
    #[allow(missing_docs)]
    pub final_count: i32,

}



impl Default for CountUp_Result {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !count_interfaces__action__CountUp_Result__init(&mut msg as *mut _) {
        panic!("Call to count_interfaces__action__CountUp_Result__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CountUp_Result {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_Result__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_Result__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_Result__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CountUp_Result {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CountUp_Result where Self: Sized {
  const TYPE_NAME: &'static str = "count_interfaces/action/CountUp_Result";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__count_interfaces__action__CountUp_Result() }
  }
}


#[link(name = "count_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__count_interfaces__action__CountUp_Feedback() -> *const std::ffi::c_void;
}

#[link(name = "count_interfaces__rosidl_generator_c")]
extern "C" {
    fn count_interfaces__action__CountUp_Feedback__init(msg: *mut CountUp_Feedback) -> bool;
    fn count_interfaces__action__CountUp_Feedback__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CountUp_Feedback>, size: usize) -> bool;
    fn count_interfaces__action__CountUp_Feedback__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CountUp_Feedback>);
    fn count_interfaces__action__CountUp_Feedback__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CountUp_Feedback>, out_seq: *mut rosidl_runtime_rs::Sequence<CountUp_Feedback>) -> bool;
}

// Corresponds to count_interfaces__action__CountUp_Feedback
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CountUp_Feedback {

    // This member is not documented.
    #[allow(missing_docs)]
    pub current_count: i32,

}



impl Default for CountUp_Feedback {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !count_interfaces__action__CountUp_Feedback__init(&mut msg as *mut _) {
        panic!("Call to count_interfaces__action__CountUp_Feedback__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CountUp_Feedback {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_Feedback__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_Feedback__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_Feedback__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CountUp_Feedback {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CountUp_Feedback where Self: Sized {
  const TYPE_NAME: &'static str = "count_interfaces/action/CountUp_Feedback";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__count_interfaces__action__CountUp_Feedback() }
  }
}


#[link(name = "count_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__count_interfaces__action__CountUp_FeedbackMessage() -> *const std::ffi::c_void;
}

#[link(name = "count_interfaces__rosidl_generator_c")]
extern "C" {
    fn count_interfaces__action__CountUp_FeedbackMessage__init(msg: *mut CountUp_FeedbackMessage) -> bool;
    fn count_interfaces__action__CountUp_FeedbackMessage__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CountUp_FeedbackMessage>, size: usize) -> bool;
    fn count_interfaces__action__CountUp_FeedbackMessage__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CountUp_FeedbackMessage>);
    fn count_interfaces__action__CountUp_FeedbackMessage__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CountUp_FeedbackMessage>, out_seq: *mut rosidl_runtime_rs::Sequence<CountUp_FeedbackMessage>) -> bool;
}

// Corresponds to count_interfaces__action__CountUp_FeedbackMessage
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CountUp_FeedbackMessage {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::rmw::UUID,


    // This member is not documented.
    #[allow(missing_docs)]
    pub feedback: super::super::action::rmw::CountUp_Feedback,

}



impl Default for CountUp_FeedbackMessage {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !count_interfaces__action__CountUp_FeedbackMessage__init(&mut msg as *mut _) {
        panic!("Call to count_interfaces__action__CountUp_FeedbackMessage__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CountUp_FeedbackMessage {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_FeedbackMessage__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_FeedbackMessage__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_FeedbackMessage__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CountUp_FeedbackMessage {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CountUp_FeedbackMessage where Self: Sized {
  const TYPE_NAME: &'static str = "count_interfaces/action/CountUp_FeedbackMessage";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__count_interfaces__action__CountUp_FeedbackMessage() }
  }
}




#[link(name = "count_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__count_interfaces__action__CountUp_SendGoal_Request() -> *const std::ffi::c_void;
}

#[link(name = "count_interfaces__rosidl_generator_c")]
extern "C" {
    fn count_interfaces__action__CountUp_SendGoal_Request__init(msg: *mut CountUp_SendGoal_Request) -> bool;
    fn count_interfaces__action__CountUp_SendGoal_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CountUp_SendGoal_Request>, size: usize) -> bool;
    fn count_interfaces__action__CountUp_SendGoal_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CountUp_SendGoal_Request>);
    fn count_interfaces__action__CountUp_SendGoal_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CountUp_SendGoal_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<CountUp_SendGoal_Request>) -> bool;
}

// Corresponds to count_interfaces__action__CountUp_SendGoal_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CountUp_SendGoal_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::rmw::UUID,


    // This member is not documented.
    #[allow(missing_docs)]
    pub goal: super::super::action::rmw::CountUp_Goal,

}



impl Default for CountUp_SendGoal_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !count_interfaces__action__CountUp_SendGoal_Request__init(&mut msg as *mut _) {
        panic!("Call to count_interfaces__action__CountUp_SendGoal_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CountUp_SendGoal_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_SendGoal_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_SendGoal_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_SendGoal_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CountUp_SendGoal_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CountUp_SendGoal_Request where Self: Sized {
  const TYPE_NAME: &'static str = "count_interfaces/action/CountUp_SendGoal_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__count_interfaces__action__CountUp_SendGoal_Request() }
  }
}


#[link(name = "count_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__count_interfaces__action__CountUp_SendGoal_Response() -> *const std::ffi::c_void;
}

#[link(name = "count_interfaces__rosidl_generator_c")]
extern "C" {
    fn count_interfaces__action__CountUp_SendGoal_Response__init(msg: *mut CountUp_SendGoal_Response) -> bool;
    fn count_interfaces__action__CountUp_SendGoal_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CountUp_SendGoal_Response>, size: usize) -> bool;
    fn count_interfaces__action__CountUp_SendGoal_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CountUp_SendGoal_Response>);
    fn count_interfaces__action__CountUp_SendGoal_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CountUp_SendGoal_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<CountUp_SendGoal_Response>) -> bool;
}

// Corresponds to count_interfaces__action__CountUp_SendGoal_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CountUp_SendGoal_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub accepted: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::rmw::Time,

}



impl Default for CountUp_SendGoal_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !count_interfaces__action__CountUp_SendGoal_Response__init(&mut msg as *mut _) {
        panic!("Call to count_interfaces__action__CountUp_SendGoal_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CountUp_SendGoal_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_SendGoal_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_SendGoal_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_SendGoal_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CountUp_SendGoal_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CountUp_SendGoal_Response where Self: Sized {
  const TYPE_NAME: &'static str = "count_interfaces/action/CountUp_SendGoal_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__count_interfaces__action__CountUp_SendGoal_Response() }
  }
}


#[link(name = "count_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__count_interfaces__action__CountUp_GetResult_Request() -> *const std::ffi::c_void;
}

#[link(name = "count_interfaces__rosidl_generator_c")]
extern "C" {
    fn count_interfaces__action__CountUp_GetResult_Request__init(msg: *mut CountUp_GetResult_Request) -> bool;
    fn count_interfaces__action__CountUp_GetResult_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CountUp_GetResult_Request>, size: usize) -> bool;
    fn count_interfaces__action__CountUp_GetResult_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CountUp_GetResult_Request>);
    fn count_interfaces__action__CountUp_GetResult_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CountUp_GetResult_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<CountUp_GetResult_Request>) -> bool;
}

// Corresponds to count_interfaces__action__CountUp_GetResult_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CountUp_GetResult_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::rmw::UUID,

}



impl Default for CountUp_GetResult_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !count_interfaces__action__CountUp_GetResult_Request__init(&mut msg as *mut _) {
        panic!("Call to count_interfaces__action__CountUp_GetResult_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CountUp_GetResult_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_GetResult_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_GetResult_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_GetResult_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CountUp_GetResult_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CountUp_GetResult_Request where Self: Sized {
  const TYPE_NAME: &'static str = "count_interfaces/action/CountUp_GetResult_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__count_interfaces__action__CountUp_GetResult_Request() }
  }
}


#[link(name = "count_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__count_interfaces__action__CountUp_GetResult_Response() -> *const std::ffi::c_void;
}

#[link(name = "count_interfaces__rosidl_generator_c")]
extern "C" {
    fn count_interfaces__action__CountUp_GetResult_Response__init(msg: *mut CountUp_GetResult_Response) -> bool;
    fn count_interfaces__action__CountUp_GetResult_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CountUp_GetResult_Response>, size: usize) -> bool;
    fn count_interfaces__action__CountUp_GetResult_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CountUp_GetResult_Response>);
    fn count_interfaces__action__CountUp_GetResult_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CountUp_GetResult_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<CountUp_GetResult_Response>) -> bool;
}

// Corresponds to count_interfaces__action__CountUp_GetResult_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CountUp_GetResult_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub status: i8,


    // This member is not documented.
    #[allow(missing_docs)]
    pub result: super::super::action::rmw::CountUp_Result,

}



impl Default for CountUp_GetResult_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !count_interfaces__action__CountUp_GetResult_Response__init(&mut msg as *mut _) {
        panic!("Call to count_interfaces__action__CountUp_GetResult_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CountUp_GetResult_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_GetResult_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_GetResult_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { count_interfaces__action__CountUp_GetResult_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CountUp_GetResult_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CountUp_GetResult_Response where Self: Sized {
  const TYPE_NAME: &'static str = "count_interfaces/action/CountUp_GetResult_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__count_interfaces__action__CountUp_GetResult_Response() }
  }
}






#[link(name = "count_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__count_interfaces__action__CountUp_SendGoal() -> *const std::ffi::c_void;
}

// Corresponds to count_interfaces__action__CountUp_SendGoal
#[allow(missing_docs, non_camel_case_types)]
pub struct CountUp_SendGoal;

impl rosidl_runtime_rs::Service for CountUp_SendGoal {
    type Request = CountUp_SendGoal_Request;
    type Response = CountUp_SendGoal_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__count_interfaces__action__CountUp_SendGoal() }
    }
}




#[link(name = "count_interfaces__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__count_interfaces__action__CountUp_GetResult() -> *const std::ffi::c_void;
}

// Corresponds to count_interfaces__action__CountUp_GetResult
#[allow(missing_docs, non_camel_case_types)]
pub struct CountUp_GetResult;

impl rosidl_runtime_rs::Service for CountUp_GetResult {
    type Request = CountUp_GetResult_Request;
    type Response = CountUp_GetResult_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__count_interfaces__action__CountUp_GetResult() }
    }
}


