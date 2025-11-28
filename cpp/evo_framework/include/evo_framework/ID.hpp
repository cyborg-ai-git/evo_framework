/**
 * ==================================================================================================
 * CyborgAI
 * CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
 * https://github.com/cyborg-ai-git
 * ==================================================================================================
 */

#pragma once

#include <array>
#include <cstdint>

namespace evo_framework {

    using TypeID = std::array<uint8_t, 32>;

    /**
     * A trait representing a generic entity with a unique identifier.
     */
    class ID {
    public:
        virtual ~ID() = default;

        virtual TypeID get_id() const = 0;

        virtual void set_id(const TypeID& id) = 0;
    };

} // namespace evo_framework
