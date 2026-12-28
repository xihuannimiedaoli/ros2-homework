# ROS2 第四次考核

Ubuntu 22.04.5 LTS + ROS2 Humble

## 编译
source /opt/ros/humble/setup.bash
colcon build
source install/setup.bash

## 任务1
ros2 run topic_add num_publisher
ros2 run topic_add num_print
ros2 run topic_add num_add

## 任务2
ros2 run count_action count_server
ros2 run count_action count_client 5
ros2 run count_action count_client 0
ros2 run count_action count_client 10 --cancel-after-3
