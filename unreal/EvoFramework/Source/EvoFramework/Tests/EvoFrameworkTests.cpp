// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

#include "Misc/AutomationTest.h"
#include "../Public/IEvo.h"
#include "../Public/ID.h"
#include "../Public/EnumError.h"
#include "../Public/EnumErrorMessage.h"

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FEvoVersionTest, "EvoFramework.Version.EvoVersion", EAutomationTestFlags::ApplicationContextMask | EAutomationTestFlags::ProductFilter)
bool FEvoVersionTest::RunTest(const FString& Parameters)
{
    TestEqual("EVO_VERSION should be 0", static_cast<uint64>(EVO_VERSION), static_cast<uint64>(0));
    return true;
}

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FTypeIDSizeTest, "EvoFramework.TypeID.Size", EAutomationTestFlags::ApplicationContextMask | EAutomationTestFlags::ProductFilter)
bool FTypeIDSizeTest::RunTest(const FString& Parameters)
{
    FTypeID ID;
    TestEqual("TypeID should have 32 bytes", ID.Data.Num(), 32);
    return true;
}

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FEnumErrorValuesTest, "EvoFramework.EnumError.Values", EAutomationTestFlags::ApplicationContextMask | EAutomationTestFlags::ProductFilter)
bool FEnumErrorValuesTest::RunTest(const FString& Parameters)
{
    TestEqual("InternalError should be 0", static_cast<uint8>(EEnumError::InternalError), static_cast<uint8>(0));
    TestEqual("NotValidKeypair should be 1", static_cast<uint8>(EEnumError::NotValidKeypair), static_cast<uint8>(1));
    TestEqual("NotValidPk should be 2", static_cast<uint8>(EEnumError::NotValidPk), static_cast<uint8>(2));
    return true;
}

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FSimpleErrorMessageTest, "EvoFramework.ErrorMessage.Simple", EAutomationTestFlags::ApplicationContextMask | EAutomationTestFlags::ProductFilter)
bool FSimpleErrorMessageTest::RunTest(const FString& Parameters)
{
    FSimpleErrorMessage Error;
    Error.Error = EEnumError::InternalError;
    Error.Message = TEXT("Test error");
    
    TestEqual("Error should be InternalError", Error.Error, EEnumError::InternalError);
    TestEqual("Message should match", Error.Message, FString(TEXT("Test error")));
    return true;
}

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FStackErrorMessageTest, "EvoFramework.ErrorMessage.Stack", EAutomationTestFlags::ApplicationContextMask | EAutomationTestFlags::ProductFilter)
bool FStackErrorMessageTest::RunTest(const FString& Parameters)
{
    FStackErrorMessage Error;
    Error.Error = EEnumError::NotValidApi;
    Error.Message = TEXT("API error");
    Error.StackTrace = TEXT("Stack trace");
    
    TestEqual("Error should be NotValidApi", Error.Error, EEnumError::NotValidApi);
    TestEqual("Message should match", Error.Message, FString(TEXT("API error")));
    TestEqual("Stack should match", Error.StackTrace, FString(TEXT("Stack trace")));
    return true;
}

IMPLEMENT_SIMPLE_AUTOMATION_TEST(FAiErrorMessageTest, "EvoFramework.ErrorMessage.Ai", EAutomationTestFlags::ApplicationContextMask | EAutomationTestFlags::ProductFilter)
bool FAiErrorMessageTest::RunTest(const FString& Parameters)
{
    FAiErrorMessage Error;
    Error.Error = EEnumError::NotValidData;
    Error.EvoVersion = 1;
    Error.Level = 2;
    Error.Line = 42;
    Error.Message = TEXT("AI error");
    
    TestEqual("Error should be NotValidData", Error.Error, EEnumError::NotValidData);
    TestEqual("EvoVersion should be 1", Error.EvoVersion, static_cast<uint64>(1));
    TestEqual("Level should be 2", Error.Level, static_cast<uint8>(2));
    TestEqual("Line should be 42", Error.Line, static_cast<uint32>(42));
    TestEqual("Message should match", Error.Message, FString(TEXT("AI error")));
    return true;
}

// Performance Tests
IMPLEMENT_SIMPLE_AUTOMATION_TEST(FTypeIDCreationPerf, "EvoFramework.Performance.TypeIDCreation", EAutomationTestFlags::ApplicationContextMask | EAutomationTestFlags::PerfFilter)
bool FTypeIDCreationPerf::RunTest(const FString& Parameters)
{
    int32 Iterations = 10000;
    double StartTime = FPlatformTime::Seconds();
    
    for (int32 i = 0; i < Iterations; ++i)
    {
        FTypeID ID;
    }
    
    double EndTime = FPlatformTime::Seconds();
    double AverageTime = (EndTime - StartTime) / Iterations;
    
    UE_LOG(LogTemp, Log, TEXT("TypeID creation average time: %f seconds"), AverageTime);
    return true;
}
