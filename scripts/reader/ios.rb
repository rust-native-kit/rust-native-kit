# Generate the disposable UI test runner in an empty directory.
require 'xcodeproj'
require 'fileutils'
FileUtils.cp(ARGV.fetch(0, File.join(__dir__, 'Reader.swift')), 'Reader.swift')
project = Xcodeproj::Project.new('Reader.xcodeproj')
tests = project.new_target(:ui_test_bundle, 'ReaderTests', :ios, '16.0')
tests.add_file_references([project.new_file('Reader.swift')])
tests.build_configurations.each do |config|
  config.build_settings.merge!({
    'PRODUCT_BUNDLE_IDENTIFIER' => 'dev.rnkit.readertests',
    'GENERATE_INFOPLIST_FILE' => 'YES',
    'PRODUCT_NAME' => '$(TARGET_NAME)',
    'SWIFT_VERSION' => '5.0',
    'TARGETED_DEVICE_FAMILY' => '1,2',
    'IPHONEOS_DEPLOYMENT_TARGET' => '16.0'
  })
end
project.save
scheme = Xcodeproj::XCScheme.new
scheme.add_build_target(tests)
scheme.add_test_target(tests)
scheme.test_action.build_configuration = 'Release'
scheme.save_as(project.path, 'ReaderTests', true)
