/**
 * ==================================================================================================
 * CyborgAI
 * CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
 * https://github.com/cyborg-ai-git
 * ==================================================================================================
 */

#ifndef EVO_FRAMEWORK_I_EVO_H
#define EVO_FRAMEWORK_I_EVO_H

#include <stdint.h>

#define EVO_VERSION 0

typedef struct IEvo IEvo;

struct IEvo {
    uint64_t (*get_evo_version)(const IEvo* self);
};

static inline uint64_t evo_version() {
    return EVO_VERSION;
}

#endif /* EVO_FRAMEWORK_I_EVO_H */
