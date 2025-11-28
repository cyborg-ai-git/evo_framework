// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

#pragma once

#include "CoreMinimal.h"
#include "UObject/Interface.h"
#include "../ID.h"
#include "../IQuery.h"
#include "IMemory.generated.h"

/**
 * Represents core foundational operations for managing entity collections.
 */
UINTERFACE(MinimalAPI, Blueprintable)
class UIMemory : public UInterface
{
    GENERATED_BODY()
};

template<typename V>
class EVOFRAMEWORK_API IIMemory
{
    GENERATED_BODY()

public:
    virtual void DoSet(V* Entity) = 0;
    virtual void DoSetWithId(const FTypeID& Id, V* Entity) = 0;
    virtual V* DoGet(const FTypeID& Id) const = 0;
    virtual TArray<V*> DoQuery(const IIQuery<V>& Query) const = 0;
    virtual void DoDel(const FTypeID& Id) = 0;
    virtual void DoClear() = 0;
    virtual TArray<uint8> ToBytes() const = 0;
};
