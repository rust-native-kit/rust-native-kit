#import <React-RCTAppDelegate/RCTDefaultReactNativeFactoryDelegate.h>
#import <React-RCTAppDelegate/RCTReactNativeFactory.h>
#import <ReactAppDependencyProvider/RCTAppDependencyProvider.h>

@interface TrialDelegate : RCTDefaultReactNativeFactoryDelegate
@end

@implementation TrialDelegate
- (NSURL *)bundleURL {
    return [NSBundle.mainBundle URLForResource:@"main" withExtension:@"jsbundle"];
}
- (NSURL *)sourceURLForBridge:(RCTBridge *)bridge { return self.bundleURL; }
@end

extern "C" UIView *makeFabricView(void) {
    static TrialDelegate *delegate;
    static RCTReactNativeFactory *factory;
    delegate = [TrialDelegate new];
    delegate.dependencyProvider = [RCTAppDependencyProvider new];
    factory = [[RCTReactNativeFactory alloc] initWithDelegate:delegate];
    return [factory.rootViewFactory viewWithModuleName:@"InputComparison"];
}
