import sys
import rclpy
from rclpy.node import Node
from rclpy.action import ActionClient
from action_msgs.msg import GoalStatus
from count_interfaces.action import CountUp

class CountClient(Node):
    def __init__(self, cancel_after=0):
        super().__init__('count_client')
        self.client = ActionClient(self, CountUp, 'count_up')
        self.goal_handle = None
        self.feedback_count = 0
        self.cancel_after = cancel_after

    def feedback_cb(self, feedback_msg):
        self.feedback_count += 1
        self.get_logger().info(f'Feedback: {feedback_msg.feedback.current_count}')
        if self.cancel_after > 0 and self.feedback_count == self.cancel_after:
            if self.goal_handle is not None:
                self.get_logger().info('收到第3次反馈，发起取消')
                self.goal_handle.cancel_goal_async()

    def send(self, target):
        self.client.wait_for_server()
        goal = CountUp.Goal()
        goal.target = target

        send_future = self.client.send_goal_async(goal, feedback_callback=self.feedback_cb)
        rclpy.spin_until_future_complete(self, send_future)
        self.goal_handle = send_future.result()

        if not self.goal_handle.accepted:
            print('目标被拒绝')
            return

        print('目标被接受')
        result_future = self.goal_handle.get_result_async()
        rclpy.spin_until_future_complete(self, result_future)
        result = result_future.result()

        if result.status == GoalStatus.STATUS_CANCELED:
            print(f'CANCELED, final_count={result.result.final_count}')
        elif result.status == GoalStatus.STATUS_SUCCEEDED:
            print(f'SUCCEEDED, final_count={result.result.final_count}')
        else:
            print(f'STATUS={result.status}, final_count={result.result.final_count}')

def main(args=None):
    rclpy.init(args=args)
    target = int(sys.argv[1])
    cancel_after = 3 if '--cancel-after-3' in sys.argv else 0
    node = CountClient(cancel_after)
    node.send(target)
    node.destroy_node()
    rclpy.shutdown()

if __name__ == '__main__':
    main()
