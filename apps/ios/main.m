#import <UIKit/UIKit.h>
#import <AVFoundation/AVFoundation.h>
#import <Speech/Speech.h>
#include <stdatomic.h>
extern void ubuzima_ios_main(void);
static _Atomic(float) keyboardHeight = 0;
float ubuzima_keyboard_height(void) { return atomic_load(&keyboardHeight); }
float ubuzima_safe_top(void) {
 for (UIScene *scene in UIApplication.sharedApplication.connectedScenes) {
  if ([scene isKindOfClass:UIWindowScene.class]) {
   for (UIWindow *window in ((UIWindowScene *)scene).windows) if (window.isKeyWindow) return window.safeAreaInsets.top;
  }
 }
 return 0;
}
float ubuzima_safe_bottom(void) {
 for (UIScene *scene in UIApplication.sharedApplication.connectedScenes) {
  if ([scene isKindOfClass:UIWindowScene.class]) {
   for (UIWindow *window in ((UIWindowScene *)scene).windows) if (window.isKeyWindow) return window.safeAreaInsets.bottom;
  }
 }
 return 0;
}
int main(int argc, char *argv[]) {
 @autoreleasepool {
  [[NSNotificationCenter defaultCenter] addObserverForName:UIKeyboardWillChangeFrameNotification object:nil queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *note){
   CGRect frame=[note.userInfo[UIKeyboardFrameEndUserInfoKey] CGRectValue];
   atomic_store(&keyboardHeight,MAX(0,UIScreen.mainScreen.bounds.size.height-frame.origin.y));
  }];
  [[NSNotificationCenter defaultCenter] addObserverForName:UIKeyboardWillHideNotification object:nil queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *note){atomic_store(&keyboardHeight,0);}];
  // No network speech request is made. A future recognizer must require supportsOnDeviceRecognition.
  ubuzima_ios_main();
 }
 return 0;
}
