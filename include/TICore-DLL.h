#ifndef TICORE_DLL_H
#define TICORE_DLL_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define TICORE_MODE_SYSTEM 0u
#define TICORE_MODE_TRUSTED_INSTALLER 1u
#define TICORE_FLAG_HEADLESS 1u

typedef int32_t (*TICore_Run_Fn)(
    uint32_t mode,
    const uint16_t *command_line,
    uint32_t flags,
    uint16_t *error_buffer,
    uint32_t error_buffer_len);
typedef const char *(*TICore_GetVersion_Fn)(void);

/* Direct declarations are also usable with a compatible import library. */
int32_t TICore_Run(
    uint32_t mode,
    const uint16_t *command_line,
    uint32_t flags,
    uint16_t *error_buffer,
    uint32_t error_buffer_len);
const char *TICore_GetVersion(void);

#ifdef __cplusplus
}
#endif
#endif /* TICORE_DLL_H */
