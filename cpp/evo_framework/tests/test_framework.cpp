// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

#include <gtest/gtest.h>
#include "../include/evo_framework/IEvo.hpp"
#include "../include/evo_framework/ID.hpp"
#include "../include/evo_framework/EnumError.hpp"
#include "../include/evo_framework/EnumErrorMessage.hpp"

using namespace evo_framework;

TEST(EvoFrameworkTest, EvoVersion) {
    EXPECT_EQ(EVO_VERSION, 0);
}

TEST(EvoFrameworkTest, TypeIDSize) {
    TypeID id = {0};
    EXPECT_EQ(id.size(), 32);
}

TEST(EvoFrameworkTest, EnumErrorValues) {
    EXPECT_EQ(static_cast<int>(EnumError::InternalError), 0);
    EXPECT_EQ(static_cast<int>(EnumError::NotValidKeypair), 1);
    EXPECT_EQ(static_cast<int>(EnumError::NotValidPk), 2);
}

TEST(EvoFrameworkTest, SimpleErrorMessage) {
    SimpleErrorMessage error;
    error.error = EnumError::InternalError;
    error.message = "Test error";
    
    EXPECT_EQ(error.error, EnumError::InternalError);
    EXPECT_EQ(error.message, "Test error");
}

TEST(EvoFrameworkTest, StackErrorMessage) {
    StackErrorMessage error;
    error.error = EnumError::NotValidApi;
    error.message = "API error";
    error.stack = "Stack trace";
    
    EXPECT_EQ(error.error, EnumError::NotValidApi);
    EXPECT_EQ(error.message, "API error");
    EXPECT_EQ(error.stack, "Stack trace");
}

TEST(EvoFrameworkTest, AiErrorMessage) {
    AiErrorMessage error;
    error.error = EnumError::NotValidData;
    error.evo_version_val = 1;
    error.level = 2;
    error.line = 42;
    error.message = "AI error";
    
    EXPECT_EQ(error.error, EnumError::NotValidData);
    EXPECT_EQ(error.evo_version_val, 1);
    EXPECT_EQ(error.level, 2);
    EXPECT_EQ(error.line, 42);
    EXPECT_EQ(error.message, "AI error");
}

int main(int argc, char **argv) {
    ::testing::InitGoogleTest(&argc, argv);
    return RUN_ALL_TESTS();
}
