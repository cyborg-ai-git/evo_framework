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

    using TypeTime = uint64_t;

    /**
     * Provides an interface for managing time-related information.
     */
    class ITime {
    public:
        virtual ~ITime() = default;

        virtual TypeTime get_time() const = 0;

        virtual void set_time(TypeTime time) = 0;
    };

} // namespace evo_framework
