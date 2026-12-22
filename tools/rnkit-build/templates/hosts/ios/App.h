#import <UIKit/UIKit.h>

uint64_t rnkit_open(void);
UIView * _Nullable rnkit_view(uint64_t key);
uint8_t rnkit_open_url(uint64_t key, const char * _Nonnull url);
void rnkit_close(uint64_t key);
void rnkit_device_ready(void);
