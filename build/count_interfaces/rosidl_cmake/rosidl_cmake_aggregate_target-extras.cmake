# generated from rosidl_cmake/cmake/rosidl_cmake_aggregate_target-extras.cmake.in

# Create a convenience aggregate target count_interfaces::count_interfaces
# that links all generated interface targets, so downstream packages can use
# a single modern CMake target name instead of ${count_interfaces_TARGETS}.
if(count_interfaces_TARGETS AND NOT TARGET count_interfaces::count_interfaces)
  add_library(count_interfaces::count_interfaces INTERFACE IMPORTED)
  set_target_properties(count_interfaces::count_interfaces PROPERTIES
    INTERFACE_LINK_LIBRARIES "${count_interfaces_TARGETS}")
endif()
