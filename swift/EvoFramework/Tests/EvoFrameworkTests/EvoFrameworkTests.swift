// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import XCTest
@testable import EvoFramework

final class EvoFrameworkTests: XCTestCase {
    
    func testEvoVersion() {
        XCTAssertEqual(EVO_VERSION, 0)
    }
    
    func testTypeIDSize() {
        let id = Data(repeating: 0, count: 32)
        XCTAssertEqual(id.count, 32)
    }
    
    func testEnumErrorValues() {
        XCTAssertEqual(EnumError.internalError.rawValue, 0)
        XCTAssertEqual(EnumError.notValidKeypair.rawValue, 1)
        XCTAssertEqual(EnumError.notValidPk.rawValue, 2)
    }
    
    func testSimpleErrorMessage() {
        let error = EnumErrorMessage.simple(
            error: .internalError,
            message: "Test error"
        )
        
        if case .simple(let err, let msg) = error {
            XCTAssertEqual(err, .internalError)
            XCTAssertEqual(msg, "Test error")
        } else {
            XCTFail("Expected simple error variant")
        }
    }
    
    func testStackErrorMessage() {
        let error = EnumErrorMessage.stack(
            error: .notValidApi,
            message: "API error",
            stack: "Stack trace"
        )
        
        if case .stack(let err, let msg, let stack) = error {
            XCTAssertEqual(err, .notValidApi)
            XCTAssertEqual(msg, "API error")
            XCTAssertEqual(stack, "Stack trace")
        } else {
            XCTFail("Expected stack error variant")
        }
    }
    
    func testAiErrorMessage() {
        let error = EnumErrorMessage.ai(
            error: .notValidData,
            evoVersion: 1,
            level: 2,
            line: 42,
            message: "AI error"
        )
        
        if case .ai(let err, let version, let level, let line, let msg) = error {
            XCTAssertEqual(err, .notValidData)
            XCTAssertEqual(version, 1)
            XCTAssertEqual(level, 2)
            XCTAssertEqual(line, 42)
            XCTAssertEqual(msg, "AI error")
        } else {
            XCTFail("Expected AI error variant")
        }
    }
    
    // MARK: - Performance Tests
    
    func testPerformanceEvoVersion() {
        measure {
            _ = EVO_VERSION
        }
    }
    
    func testPerformanceTypeIDCreation() {
        measure {
            _ = Data(repeating: 0, count: 32)
        }
    }
    
    func testPerformanceSimpleErrorCreation() {
        measure {
            _ = EnumErrorMessage.simple(
                error: .internalError,
                message: "Test error"
            )
        }
    }
}
