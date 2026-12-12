#pragma once
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif

/* UTF-8 JSON. Copy the borrowed payload within the callback if you need to retain it. */
typedef void (*dualui_event)(const uint8_t *json, size_t length, void *user);
/* Call on the main thread. Blocks until closed.
   Returns 0 for success, 1 for invalid input, 2 for startup error, 3 for panic. */
int32_t dualui_run(const uint8_t *json, size_t length, dualui_event callback, void *user);

#ifdef __cplusplus
}
#endif
