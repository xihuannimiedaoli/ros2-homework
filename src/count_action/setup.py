from setuptools import find_packages, setup

package_name = 'count_action'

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
    description='count action task',
    license='TODO: License declaration',
    tests_require=['pytest'],
    entry_points={
        'console_scripts': [
            'count_server = count_action.count_server:main',
            'count_client = count_action.count_client:main',
        ],
    },
)
