// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

#pragma once

#include "CoreMinimal.h"
#include "UObject/Interface.h"
#include "../IEvo.h"
#include "IAiEntity.generated.h"

/**
 * An interface for entities that need to be compatible with AI systems.
 */
UINTERFACE(MinimalAPI, Blueprintable)
class UIAiEntity : public UInterface
{
    GENERATED_BODY()
};

class EVOFRAMEWORK_API IIAiEntity : public IIEvo
{
    GENERATED_BODY()

public:
    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework|AI")
    FString GetAiSchema() const;

    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework|AI")
    FString ToAi(uint8 Level) const;

    // Static method would need specific implementation
    // static IAiEntity* FromAi(const FString& AiEntity, uint8 Level);
};
