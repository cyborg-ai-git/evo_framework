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
#include "../IEvo.hpp"
#include "../EnumError.hpp"

namespace evo_framework {

    /**
     * A trait for implementing graphical user interface components.
     */
    template<typename Input, typename Output>
    class IGui : public ID, public IEvo {
    public:
        virtual ~IGui() = default;

        virtual std::future<void> on_view() = 0;

        virtual std::future<void> on_hide() = 0;

        virtual Output do_view(const Input& obj) = 0;

        virtual std::future<void> do_hide(const Input& obj) = 0;

        virtual Output do_update(const Input& obj) = 0;
    };

} // namespace evo_framework
