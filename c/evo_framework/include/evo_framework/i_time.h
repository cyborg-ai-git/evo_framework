/**
 * ==================================================================================================
 * CyborgAI
 * CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
 * https://github.com/cyborg-ai-git
 * ==================================================================================================
 */

#ifndef EVO_FRAMEWORK_I_TIME_H
#define EVO_FRAMEWORK_I_TIME_H

#include <stdint.h>

typedef uint64_t TypeTime;

typedef struct ITime ITime;

struct ITime {
    TypeTime (*get_time)(const ITime* self);
    void (*set_time)(ITime* self, TypeTime time);
};

#endif /* EVO_FRAMEWORK_I_TIME_H */
