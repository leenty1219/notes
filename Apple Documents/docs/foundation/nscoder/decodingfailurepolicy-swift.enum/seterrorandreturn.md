---
title: "NSCoder.DecodingFailurePolicy.setErrorAndReturn"
path: /documentation/foundation/nscoder/decodingfailurepolicy-swift.enum/seterrorandreturn
url: https://developer.apple.com/documentation/foundation/nscoder/decodingfailurepolicy-swift.enum/seterrorandreturn
kind: case
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSCoder.DecodingFailurePolicy.setErrorAndReturn

*Case*

A failure policy that directs the coder to capture the failure as an error object.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case setErrorAndReturn
```

## Discussion

On decode failure, the [`NSCoder`](../../nscoder.md) will capture the failure as an [`NSError`](../../nserror.md), and prevent further decodes (by returning `0` / `nil` equivalent as appropriate).

Use this policy if you know that all encoded objects use [`failWithError(_:)`](../failwitherror(__)~80b2a6.md) to communicate decode failures and don’t raise exceptions for error propagation.

## See Also

### Failure Policies

- [`NSCoder.DecodingFailurePolicy.raiseException`](raiseexception.md) — A failure policy that directs the coder to raise an exception.
