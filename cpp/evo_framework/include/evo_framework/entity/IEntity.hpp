/**
 * ==================================================================================================
 * CyborgAI
 * CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
 * https://github.com/cyborg-ai-git
 * ==================================================================================================
 */

#pragma once

#include <vector>
#include <string>
#include <memory>
#include "../IEvo.hpp"
#include "../ID.hpp"
#include "../ITime.hpp"
#include "../EnumError.hpp"

namespace evo_framework {

    /**
     * A base class representing an object-safe entity for data modeling and persistence.
     */
    class IEntity : public IEvo, public ID, public ITime {
    public:
        virtual ~IEntity() = default;

        virtual std::vector<uint8_t> to_bytes() const = 0;

        static std::shared_ptr<IEntity> from_bytes(const std::vector<uint8_t>& data);

        virtual std::shared_ptr<IEntity> from_bytes_instance(const std::vector<uint8_t>& data) const = 0;

        virtual std::string to_string() const = 0;
    };

} // namespace evo_framework
