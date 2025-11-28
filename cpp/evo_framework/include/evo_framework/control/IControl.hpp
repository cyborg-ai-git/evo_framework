/**
 * ==================================================================================================
 * CyborgAI
 * CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
 * https://github.com/cyborg-ai-git
 * ==================================================================================================
 */

#pragma once

#include <future>
#include "../ID.hpp"
#include "../EnumError.hpp"

namespace evo_framework {

    /**
     * Defines the core lifecycle control interface for objects in the framework.
     */
    class IControl : public ID {
    public:
        virtual ~IControl() = default;

        virtual std::future<void> do_init() = 0;

        virtual std::future<void> do_start() = 0;

        virtual std::future<void> do_stop() = 0;
    };

} // namespace evo_framework
