import time
import rclpy
from rclpy.node import Node
from rclpy.action import ActionServer, GoalResponse, CancelResponse
from rclpy.callback_groups import ReentrantCallbackGroup
from rclpy.executors import MultiThreadedExecutor
from count_interfaces.action import CountUp

class CountServer(Node):
    def __init__(self):
        super().__init__('count_server')
        self.server = ActionServer(
            self,
            CountUp,
            'count_up',
            execute_callback=self.execute_cb,
            goal_callback=self.goal_cb,
            cancel_callback=self.cancel_cb,
            callback_group=ReentrantCallbackGroup()
        )

    def goal_cb(self, goal_request):
        if goal_request.target <= 0:
            self.get_logger().warn('目标 <= 0，拒绝执行')
            return GoalResponse.REJECT
        return GoalResponse.ACCEPT

    def cancel_cb(self, goal_handle):
        self.get_logger().info('收到取消请求')
        return CancelResponse.ACCEPT

    def execute_cb(self, goal_handle):
        target = goal_handle.request.target
        feedback = CountUp.Feedback()
        result = CountUp.Result()
        current = 0

        for i in range(1, target + 1):
            if goal_handle.is_cancel_requested:
                goal_handle.canceled()
                result.final_count = current
                self.get_logger().info(f'已取消，实际计数={current}')
                return result

            time.sleep(1.0)
            current = i
            feedback.current_count = current
            goal_handle.publish_feedback(feedback)
            self.get_logger().info(f'反馈 current_count={current}')

        goal_handle.succeed()
        result.final_count = current
        self.get_logger().info(f'完成 final_count={current}')
        return result

def main(args=None):
    rclpy.init(args=args)
    node = CountServer()
    executor = MultiThreadedExecutor()
    rclpy.spin(node, executor)
    node.destroy_node()
    rclpy.shutdown()

if __name__ == '__main__':
    main()
