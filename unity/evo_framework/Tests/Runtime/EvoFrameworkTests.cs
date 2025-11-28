// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

using NUnit.Framework;
using EvoFramework;
using System;

namespace EvoFramework.Tests
{
    [TestFixture]
    public class EvoFrameworkTests
    {
        [Test]
        public void TestEvoVersion()
        {
            Assert.AreEqual(0ul, Version.EVO_VERSION);
        }

        [Test]
        public void TestTypeIDSize()
        {
            var id = new TypeID(new byte[32]);
            Assert.AreEqual(32, id.Data.Length);
        }

        [Test]
        public void TestEnumErrorValues()
        {
            Assert.AreEqual(0, (int)EnumError.InternalError);
            Assert.AreEqual(1, (int)EnumError.NotValidKeypair);
            Assert.AreEqual(2, (int)EnumError.NotValidPk);
        }

        [Test]
        public void TestSimpleErrorMessage()
        {
            var error = new EnumErrorMessage.Simple
            {
                Error = EnumError.InternalError,
                Message = "Test error"
            };

            Assert.AreEqual(EnumError.InternalError, error.Error);
            Assert.AreEqual("Test error", error.Message);
        }

        [Test]
        public void TestStackErrorMessage()
        {
            var error = new EnumErrorMessage.Stack
            {
                Error = EnumError.NotValidApi,
                Message = "API error",
                StackTrace = "Stack trace"
            };

            Assert.AreEqual(EnumError.NotValidApi, error.Error);
            Assert.AreEqual("API error", error.Message);
            Assert.AreEqual("Stack trace", error.StackTrace);
        }

        [Test]
        public void TestAiErrorMessage()
        {
            var error = new EnumErrorMessage.Ai
            {
                Error = EnumError.NotValidData,
                EvoVersion = 1,
                Level = 2,
                Line = 42,
                Message = "AI error"
            };

            Assert.AreEqual(EnumError.NotValidData, error.Error);
            Assert.AreEqual(1ul, error.EvoVersion);
            Assert.AreEqual(2, error.Level);
            Assert.AreEqual(42u, error.Line);
            Assert.AreEqual("AI error", error.Message);
        }

        [Test]
        [Performance]
        public void BenchmarkEvoVersion()
        {
            Measure.Method(() =>
            {
                var version = Version.EVO_VERSION;
            })
            .WarmupCount(10)
            .MeasurementCount(100)
            .Run();
        }

        [Test]
        [Performance]
        public void BenchmarkTypeIDCreation()
        {
            Measure.Method(() =>
            {
                var id = new TypeID(new byte[32]);
            })
            .WarmupCount(10)
            .MeasurementCount(100)
            .Run();
        }

        [Test]
        [Performance]
        public void BenchmarkSimpleErrorCreation()
        {
            Measure.Method(() =>
            {
                var error = new EnumErrorMessage.Simple
                {
                    Error = EnumError.InternalError,
                    Message = "Test error"
                };
            })
            .WarmupCount(10)
            .MeasurementCount(100)
            .Run();
        }
    }
}
