// The only C data shared between Swift and Rust. All pointers address
// borrowed storage except the retained object and output buffer handles.
#pragma once
#include <stdint.h>

typedef struct {
    uint64_t bits;
    const void *pointer;
    intptr_t count;
} RNKitSwiftArgument;

typedef struct {
    uint64_t bits;
    void *pointer;
    intptr_t count;
    void *owner;
    double components[6];
} RNKitSwiftOutput;
