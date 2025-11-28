/**
 * ==================================================================================================
 * CyborgAI
 * CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
 * https://github.com/cyborg-ai-git
 * ==================================================================================================
 */

#ifndef EVO_FRAMEWORK_ENUM_ERROR_MESSAGE_H
#define EVO_FRAMEWORK_ENUM_ERROR_MESSAGE_H

#include "enum_error.h"
#include <stdint.h>

typedef enum {
    EnumErrorMessageType_Simple,
    EnumErrorMessageType_Stack,
    EnumErrorMessageType_Ai
} EnumErrorMessageType;

typedef struct {
    EnumError error;
    const char* message;
} SimpleErrorMessage;

typedef struct {
    EnumError error;
    const char* message;
    const char* stack;
} StackErrorMessage;

typedef struct {
    EnumError error;
    uint64_t evo_version_val;
    uint8_t level;
    uint32_t line;
    const char* message;
} AiErrorMessage;

typedef struct {
    EnumErrorMessageType type;
    union {
        SimpleErrorMessage simple;
        StackErrorMessage stack;
        AiErrorMessage ai;
    } data;
} EnumErrorMessage;

#endif /* EVO_FRAMEWORK_ENUM_ERROR_MESSAGE_H */
