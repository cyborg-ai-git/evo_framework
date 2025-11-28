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
#include "IAiApi.generated.h"

/**
 * Defines the interface for interacting with AI capabilities.
 */
UINTERFACE(MinimalAPI, Blueprintable)
class UIAiApi : public UInterface
{
    GENERATED_BODY()
};

class EVOFRAMEWORK_API IIAiApi : public IIEvo
{
    GENERATED_BODY()

public:
    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework|AI")
    FString GetAiSchemas() const;

    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework|AI")
    void DoInitAi();

    // Note: Return type would need specific implementation for Unreal
    // virtual TTuple<FTypeID, UObject*> GetAiApi(uint64 IdApi, const FString& AiEntity) = 0;
};
