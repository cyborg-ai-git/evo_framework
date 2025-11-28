/**
 * ==================================================================================================
 * CyborgAI
 * CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
 * https://github.com/cyborg-ai-git
 * ==================================================================================================
 */

#pragma once

#include <cstdint>

namespace evo_framework {

    constexpr uint64_t EVO_VERSION = 0;

    /**
     * Represents an evolutionary versioning trait.
     */
    class IEvo {
    public:
        virtual ~IEvo() = default;

        static uint64_t evo_version() {
            return EVO_VERSION;
        }

        virtual uint64_t get_evo_version() const {
            return EVO_VERSION;
        }
    };

} // namespace evo_framework
