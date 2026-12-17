#pragma once
#include <stdint.h>

typedef struct {
    uint32_t op, argb;
    float x, y, a, b, c, d;
} RNKitElement;
typedef struct {
    uint64_t id;
    double ms;
    float x, y, pressure, tiltX, tiltY;
    uint32_t buttons;
    uint8_t phase, kind;
} RNKitPoint;
