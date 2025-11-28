// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

#pragma once

#include "CoreMinimal.h"
#include "ID.h"
#include "IQuery.generated.h"

/**
 * The IQuery interface defines the structure for creating query objects.
 */
UINTERFACE(MinimalAPI, Blueprintable)
class UIQuery : public UInterface
{
    GENERATED_BODY()
};

template<typename V>
class EVOFRAMEWORK_API IIQuery
{
    GENERATED_BODY()

public:
    virtual bool Matches(const FTypeID& Key, const V& Value) const = 0;
};
