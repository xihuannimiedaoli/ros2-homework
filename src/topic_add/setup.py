from setuptools import find_packages, setup

package_name = 'topic_add'

setup(
    name=package_name,
    version='0.0.0',
    packages=find_packages(exclude=['test']),
    data_files=[
        ('share/ament_index/resource_index/packages',
            ['resource/' + package_name]),
        ('share/' + package_name, ['package.xml']),
    ],
    install_requires=['setuptools'],
    zip_safe=True,
    maintainer='caoyuxin',
    maintainer_email='3981652689@qq.com',
    description='topic add task',
    license='TODO: License declaration',
    tests_require=['pytest'],
    entry_points={
        'console_scripts': [
            'num_publisher = topic_add.publisher:main',
            'num_print = topic_add.print_sub:main',
            'num_add = topic_add.add_sub:main',
        ],
    },
)
