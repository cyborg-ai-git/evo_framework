// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

#pragma once

#include "CoreMinimal.h"
#include "UObject/Interface.h"
#include "../IEvo.h"
#include "../ID.h"
#include "../ITime.h"
#include "IEntity.generated.h"

/**
 * A base interface representing an entity for data modeling and persistence.
 */
UINTERFACE(MinimalAPI, Blueprintable)
class UIEntity : public UInterface
{
    GENERATED_BODY()
};

class EVOFRAMEWORK_API IIEntity : public IIEvo, public IID, public IITime
{
    GENERATED_BODY()

public:
    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework")
    TArray<uint8> ToBytes() const;

    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework")
    FString ToString() const;
};
