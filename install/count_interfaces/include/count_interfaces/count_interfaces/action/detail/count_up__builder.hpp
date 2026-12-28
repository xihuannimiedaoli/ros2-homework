// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from count_interfaces:action/CountUp.idl
// generated code does not contain a copyright notice

#ifndef COUNT_INTERFACES__ACTION__DETAIL__COUNT_UP__BUILDER_HPP_
#define COUNT_INTERFACES__ACTION__DETAIL__COUNT_UP__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "count_interfaces/action/detail/count_up__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace count_interfaces
{

namespace action
{

namespace builder
{

class Init_CountUp_Goal_target
{
public:
  Init_CountUp_Goal_target()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::count_interfaces::action::CountUp_Goal target(::count_interfaces::action::CountUp_Goal::_target_type arg)
  {
    msg_.target = std::move(arg);
    return std::move(msg_);
  }

private:
  ::count_interfaces::action::CountUp_Goal msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::count_interfaces::action::CountUp_Goal>()
{
  return count_interfaces::action::builder::Init_CountUp_Goal_target();
}

}  // namespace count_interfaces


namespace count_interfaces
{

namespace action
{

namespace builder
{

class Init_CountUp_Result_final_count
{
public:
  Init_CountUp_Result_final_count()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::count_interfaces::action::CountUp_Result final_count(::count_interfaces::action::CountUp_Result::_final_count_type arg)
  {
    msg_.final_count = std::move(arg);
    return std::move(msg_);
  }

private:
  ::count_interfaces::action::CountUp_Result msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::count_interfaces::action::CountUp_Result>()
{
  return count_interfaces::action::builder::Init_CountUp_Result_final_count();
}

}  // namespace count_interfaces


namespace count_interfaces
{

namespace action
{

namespace builder
{

class Init_CountUp_Feedback_current_count
{
public:
  Init_CountUp_Feedback_current_count()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::count_interfaces::action::CountUp_Feedback current_count(::count_interfaces::action::CountUp_Feedback::_current_count_type arg)
  {
    msg_.current_count = std::move(arg);
    return std::move(msg_);
  }

private:
  ::count_interfaces::action::CountUp_Feedback msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::count_interfaces::action::CountUp_Feedback>()
{
  return count_interfaces::action::builder::Init_CountUp_Feedback_current_count();
}

}  // namespace count_interfaces


namespace count_interfaces
{

namespace action
{

namespace builder
{

class Init_CountUp_SendGoal_Request_goal
{
public:
  explicit Init_CountUp_SendGoal_Request_goal(::count_interfaces::action::CountUp_SendGoal_Request & msg)
  : msg_(msg)
  {}
  ::count_interfaces::action::CountUp_SendGoal_Request goal(::count_interfaces::action::CountUp_SendGoal_Request::_goal_type arg)
  {
    msg_.goal = std::move(arg);
    return std::move(msg_);
  }

private:
  ::count_interfaces::action::CountUp_SendGoal_Request msg_;
};

class Init_CountUp_SendGoal_Request_goal_id
{
public:
  Init_CountUp_SendGoal_Request_goal_id()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_CountUp_SendGoal_Request_goal goal_id(::count_interfaces::action::CountUp_SendGoal_Request::_goal_id_type arg)
  {
    msg_.goal_id = std::move(arg);
    return Init_CountUp_SendGoal_Request_goal(msg_);
  }

private:
  ::count_interfaces::action::CountUp_SendGoal_Request msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::count_interfaces::action::CountUp_SendGoal_Request>()
{
  return count_interfaces::action::builder::Init_CountUp_SendGoal_Request_goal_id();
}

}  // namespace count_interfaces


namespace count_interfaces
{

namespace action
{

namespace builder
{

class Init_CountUp_SendGoal_Response_stamp
{
public:
  explicit Init_CountUp_SendGoal_Response_stamp(::count_interfaces::action::CountUp_SendGoal_Response & msg)
  : msg_(msg)
  {}
  ::count_interfaces::action::CountUp_SendGoal_Response stamp(::count_interfaces::action::CountUp_SendGoal_Response::_stamp_type arg)
  {
    msg_.stamp = std::move(arg);
    return std::move(msg_);
  }

private:
  ::count_interfaces::action::CountUp_SendGoal_Response msg_;
};

class Init_CountUp_SendGoal_Response_accepted
{
public:
  Init_CountUp_SendGoal_Response_accepted()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_CountUp_SendGoal_Response_stamp accepted(::count_interfaces::action::CountUp_SendGoal_Response::_accepted_type arg)
  {
    msg_.accepted = std::move(arg);
    return Init_CountUp_SendGoal_Response_stamp(msg_);
  }

private:
  ::count_interfaces::action::CountUp_SendGoal_Response msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::count_interfaces::action::CountUp_SendGoal_Response>()
{
  return count_interfaces::action::builder::Init_CountUp_SendGoal_Response_accepted();
}

}  // namespace count_interfaces


namespace count_interfaces
{

namespace action
{

namespace builder
{

class Init_CountUp_GetResult_Request_goal_id
{
public:
  Init_CountUp_GetResult_Request_goal_id()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::count_interfaces::action::CountUp_GetResult_Request goal_id(::count_interfaces::action::CountUp_GetResult_Request::_goal_id_type arg)
  {
    msg_.goal_id = std::move(arg);
    return std::move(msg_);
  }

private:
  ::count_interfaces::action::CountUp_GetResult_Request msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::count_interfaces::action::CountUp_GetResult_Request>()
{
  return count_interfaces::action::builder::Init_CountUp_GetResult_Request_goal_id();
}

}  // namespace count_interfaces


namespace count_interfaces
{

namespace action
{

namespace builder
{

class Init_CountUp_GetResult_Response_result
{
public:
  explicit Init_CountUp_GetResult_Response_result(::count_interfaces::action::CountUp_GetResult_Response & msg)
  : msg_(msg)
  {}
  ::count_interfaces::action::CountUp_GetResult_Response result(::count_interfaces::action::CountUp_GetResult_Response::_result_type arg)
  {
    msg_.result = std::move(arg);
    return std::move(msg_);
  }

private:
  ::count_interfaces::action::CountUp_GetResult_Response msg_;
};

class Init_CountUp_GetResult_Response_status
{
public:
  Init_CountUp_GetResult_Response_status()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_CountUp_GetResult_Response_result status(::count_interfaces::action::CountUp_GetResult_Response::_status_type arg)
  {
    msg_.status = std::move(arg);
    return Init_CountUp_GetResult_Response_result(msg_);
  }

private:
  ::count_interfaces::action::CountUp_GetResult_Response msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::count_interfaces::action::CountUp_GetResult_Response>()
{
  return count_interfaces::action::builder::Init_CountUp_GetResult_Response_status();
}

}  // namespace count_interfaces


namespace count_interfaces
{

namespace action
{

namespace builder
{

class Init_CountUp_FeedbackMessage_feedback
{
public:
  explicit Init_CountUp_FeedbackMessage_feedback(::count_interfaces::action::CountUp_FeedbackMessage & msg)
  : msg_(msg)
  {}
  ::count_interfaces::action::CountUp_FeedbackMessage feedback(::count_interfaces::action::CountUp_FeedbackMessage::_feedback_type arg)
  {
    msg_.feedback = std::move(arg);
    return std::move(msg_);
  }

private:
  ::count_interfaces::action::CountUp_FeedbackMessage msg_;
};

class Init_CountUp_FeedbackMessage_goal_id
{
public:
  Init_CountUp_FeedbackMessage_goal_id()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_CountUp_FeedbackMessage_feedback goal_id(::count_interfaces::action::CountUp_FeedbackMessage::_goal_id_type arg)
  {
    msg_.goal_id = std::move(arg);
    return Init_CountUp_FeedbackMessage_feedback(msg_);
  }

private:
  ::count_interfaces::action::CountUp_FeedbackMessage msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::count_interfaces::action::CountUp_FeedbackMessage>()
{
  return count_interfaces::action::builder::Init_CountUp_FeedbackMessage_goal_id();
}

}  // namespace count_interfaces

#endif  // COUNT_INTERFACES__ACTION__DETAIL__COUNT_UP__BUILDER_HPP_
