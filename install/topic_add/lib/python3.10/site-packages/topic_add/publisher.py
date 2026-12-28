import rclpy
from rclpy.node import Node
from std_msgs.msg import Int32MultiArray

class NumPublisher(Node):
    def __init__(self):
        super().__init__('num_publisher')
        self.pub = self.create_publisher(Int32MultiArray, 'nums', 10)
        self.timer = self.create_timer(1.0, self.tick)

    def tick(self):
        msg = Int32MultiArray()
        msg.data = [3, 4]
        self.pub.publish(msg)
        self.get_logger().info(f'发布 num1={msg.data[0]}, num2={msg.data[1]}')

def main(args=None):
    rclpy.init(args=args)
    node = NumPublisher()
    rclpy.spin(node)
    node.destroy_node()
    rclpy.shutdown()

if __name__ == '__main__':
    main()
