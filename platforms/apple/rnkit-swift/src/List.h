#include <stdint.h>
double rnkit_list_offset(uint64_t token, int32_t kind, int32_t index, int64_t offset, int32_t delta, uint8_t flag, double current, double viewport);
int32_t rnkit_list_count(uint64_t token);
void rnkit_list_pulled(uint64_t token);
int64_t rnkit_list_top(uint64_t token, int32_t index);
int32_t rnkit_list_at(uint64_t token, int64_t y);
uint64_t rnkit_list_key(uint64_t token, int32_t index);
char *rnkit_list_text(uint64_t token, int32_t index);
void rnkit_list_free(char *text);
void rnkit_list_recycle(uint64_t token, uint64_t slot);
