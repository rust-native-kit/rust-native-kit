# Rebuild the disposable comparison project before "pod install".
require 'xcodeproj'
project = Xcodeproj::Project.new('InputComparison.xcodeproj')
app = project.new_target(:application, 'InputComparison', :ios, '16.0')
ui = project.new_target(:ui_test_bundle, 'Taps', :ios, '16.0')
ui.add_dependency(app)
project.root_object.attributes['TargetAttributes'] = {
  ui.uuid => { 'TestTargetID' => app.uuid }
}
app.add_file_references(%w[Trial.swift Fabric.mm].map { |f| project.new_file(f) })
app.resources_build_phase.add_file_reference(project.new_file('../assets/ios/main.jsbundle'))
ui.add_file_references([project.new_file('Taps.swift')])
[app, ui].each do |target|
  target.build_configurations.each do |config|
    config.build_settings.merge!({
      'PRODUCT_BUNDLE_IDENTIFIER' => "dev.rnkit.benchmark.#{target.name}",
      'MARKETING_VERSION' => '0.1',
      'CURRENT_PROJECT_VERSION' => '1',
      'PRODUCT_NAME' => '$(TARGET_NAME)',
      'GENERATE_INFOPLIST_FILE' => 'YES',
      'SWIFT_VERSION' => '5.0',
      'CLANG_ENABLE_MODULES' => 'YES',
      'TARGETED_DEVICE_FAMILY' => '1,2',
      'IPHONEOS_DEPLOYMENT_TARGET' => '16.0',
    })
    if target == app
      config.build_settings.merge!({
        'INFOPLIST_KEY_UILaunchScreen_Generation' => 'YES',
        'INFOPLIST_KEY_UIApplicationSceneManifest_Generation' => 'YES',
        'SWIFT_OBJC_BRIDGING_HEADER' => 'Trial.h',
        'LIBRARY_SEARCH_PATHS' => ['$(inherited)', '"$(SRCROOT)/../../../../../target/aarch64-apple-ios-sim/release"'],
        'OTHER_LDFLAGS' => ['$(inherited)', '-ObjC', '-lcounter_native'],
      })
    else
      config.build_settings['TEST_TARGET_NAME'] = 'InputComparison'
    end
  end
end
project.save
scheme = Xcodeproj::XCScheme.new
scheme.configure_with_targets(app, ui)
scheme.test_action.build_configuration = 'Release'
scheme.save_as(project.path, 'InputComparison', true)
