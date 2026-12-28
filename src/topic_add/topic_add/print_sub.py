import rclpy
from rclpy.node import Node
from std_msgs.msg import Int32MultiArray

class PrintSub(Node):
    def __init__(self):
        super().__init__('num_print_sub')
        self.sub = self.create_subscription(Int32MultiArray, 'nums', self.cb, 10)

    def cb(self, msg):
        self.get_logger().info(f'收到 num1={msg.data[0]}, num2={msg.data[1]}')

def main(args=None):
    rclpy.init(args=args)
    node = PrintSub()
    rclpy.spin(node)
    node.destroy_node()
    rclpy.shutdown()

if __name__ == '__main__':
    main()
