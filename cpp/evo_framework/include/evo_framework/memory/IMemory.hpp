/**
 * ==================================================================================================
 * CyborgAI
 * CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
 * https://github.com/cyborg-ai-git
 * ==================================================================================================
 */

#pragma once

#include <memory>
#include <vector>
#include <optional>
#include "../ID.hpp"
#include "../IQuery.hpp"
#include "../entity/IEntity.hpp"

namespace evo_framework {

    /**
     * Represents core foundational operations for managing entity collections.
     */
    template<typename V>
    class IMemory {
    public:
        virtual ~IMemory() = default;

        virtual void do_set(std::shared_ptr<V> entity) = 0;

        virtual void do_set_with_id(const TypeID& id, std::shared_ptr<V> entity) = 0;

        virtual std::optional<std::shared_ptr<V>> do_get(const TypeID& id) const = 0;

        virtual std::vector<std::shared_ptr<V>> do_query(const IQuery<V>& query) const = 0;

        virtual void do_del(const TypeID& id) = 0;

        virtual void do_clear() = 0;

        virtual std::vector<uint8_t> to_bytes() const = 0;

        static std::shared_ptr<IMemory<V>> from_bytes(const std::vector<uint8_t>& data);
    };

} // namespace evo_framework
