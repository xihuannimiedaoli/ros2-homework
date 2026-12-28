import rclpy
from rclpy.node import Node
from std_msgs.msg import Int32MultiArray

class AddSub(Node):
    def __init__(self):
        super().__init__('num_add_sub')
        self.sub = self.create_subscription(Int32MultiArray, 'nums', self.cb, 10)

    def cb(self, msg):
        s = msg.data[0] + msg.data[1]
        self.get_logger().info(f'{msg.data[0]} + {msg.data[1]} = {s}')

def main(args=None):
    rclpy.init(args=args)
    node = AddSub()
    rclpy.spin(node)
    node.destroy_node()
    rclpy.shutdown()

if __name__ == '__main__':
    main()
