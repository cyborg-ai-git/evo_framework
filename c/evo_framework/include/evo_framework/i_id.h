/**
 * ==================================================================================================
 * CyborgAI
 * CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
 * https://github.com/cyborg-ai-git
 * ==================================================================================================
 */

#ifndef EVO_FRAMEWORK_ID_H
#define EVO_FRAMEWORK_ID_H

#include <stdint.h>

typedef uint8_t TypeID[32];

typedef struct ID ID;

struct ID {
    void (*get_id)(const ID* self, TypeID out_id);
    void (*set_id)(ID* self, const TypeID id);
};

#endif /* EVO_FRAMEWORK_ID_H */
