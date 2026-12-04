---
title: "buildBlock(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)"
path: /documentation/appintents/parametersummarycasebuilder/buildblock(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)
url: https://developer.apple.com/documentation/appintents/parametersummarycasebuilder/buildblock(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# buildBlock(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)

*Type Method*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static func buildBlock<C0, C1, C2, C3, C4, C5, C6, C7, C8, C9, C10, C11, C12, C13, C14, DefaultSummary>(_ c0: C0, _ c1: C1, _ c2: C2, _ c3: C3, _ c4: C4, _ c5: C5, _ c6: C6, _ c7: C7, _ c8: C8, _ c9: C9, _ c10: C10, _ c11: C11, _ c12: C12, _ c13: C13, _ c14: C14, _ default: ParameterSummaryDefaultCaseCondition<Intent, Value, DefaultSummary>) -> ParameterSummaryTupleCaseCondition<Intent, Value, (C0, C1, C2, C3, C4, C5, C6, C7, C8, C9, C10, C11, C12, C13, C14, ParameterSummaryDefaultCaseCondition<Intent, Value, DefaultSummary>)> where Intent == C0.Intent, C0 : _ParameterSummarySwitchCase, C1 : _ParameterSummarySwitchCase, C2 : _ParameterSummarySwitchCase, C3 : _ParameterSummarySwitchCase, C4 : _ParameterSummarySwitchCase, C5 : _ParameterSummarySwitchCase, C6 : _ParameterSummarySwitchCase, C7 : _ParameterSummarySwitchCase, C8 : _ParameterSummarySwitchCase, C9 : _ParameterSummarySwitchCase, C10 : _ParameterSummarySwitchCase, C11 : _ParameterSummarySwitchCase, C12 : _ParameterSummarySwitchCase, C13 : _ParameterSummarySwitchCase, C14 : _ParameterSummarySwitchCase, DefaultSummary : ParameterSummary, C0.Intent == C1.Intent, C1.Intent == C2.Intent, C2.Intent == C3.Intent, C3.Intent == C4.Intent, C4.Intent == C5.Intent, C5.Intent == C6.Intent, C6.Intent == C7.Intent, C7.Intent == C8.Intent, C8.Intent == C9.Intent, C9.Intent == C10.Intent, C10.Intent == C11.Intent, C11.Intent == C12.Intent, C12.Intent == C13.Intent, C13.Intent == C14.Intent
```

## See Also

### Building switch statement cases

- [`buildBlock(_:_:)`](buildblock(____)~266e03.md)
- [`buildBlock(_:_:_:)`](buildblock(______)~4e28c0.md)
- [`buildBlock(_:_:_:_:)`](buildblock(________)~a00974.md)
- [`buildBlock(_:_:_:_:_:)`](buildblock(__________)~e7c746.md)
- [`buildBlock(_:_:_:_:_:_:)`](buildblock(____________)~499789.md)
- [`buildBlock(_:_:_:_:_:_:_:)`](buildblock(______________)~c8ee34.md)
- [`buildBlock(_:_:_:_:_:_:_:_:)`](buildblock(________________)~0f5316.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:)`](buildblock(__________________)~6038ef.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:)`](buildblock(____________________)~d8113f.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:_:)`](buildblock(______________________)~881fbd.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:_:_:)`](buildblock(________________________)~cd10dc.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:_:_:_:)`](buildblock(__________________________)~e23116.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](buildblock(____________________________)~5efee7.md)
- [`buildBlock(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](buildblock(______________________________)~061ec2.md)
- [`ParameterSummaryTupleCaseCondition`](../parametersummarytuplecasecondition.md) — A type that represents a collection of case conditions for a specific switch statement.
