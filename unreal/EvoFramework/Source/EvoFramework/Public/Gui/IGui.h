// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

#pragma once

#include "CoreMinimal.h"
#include "UObject/Interface.h"
#include "../ID.h"
#include "../IEvo.h"
#include "IGui.generated.h"

/**
 * A trait for implementing graphical user interface components.
 */
UINTERFACE(MinimalAPI, Blueprintable)
class UIGui : public UInterface
{
    GENERATED_BODY()
};

class EVOFRAMEWORK_API IIGui : public IID, public IIEvo
{
    GENERATED_BODY()

public:
    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework")
    void OnView();

    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework")
    void OnHide();

    UFUNCTION(BlueprintCallable, BlueprintNativeEvent, Category = "EvoFramework")
    void DoHide();

    // Note: DoView and DoUpdate would need to be templated in actual implementation
    // For Blueprint compatibility, you may need specific implementations
};
