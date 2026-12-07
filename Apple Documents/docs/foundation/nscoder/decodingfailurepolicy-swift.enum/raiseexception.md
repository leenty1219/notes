---
title: "NSCoder.DecodingFailurePolicy.raiseException"
path: /documentation/foundation/nscoder/decodingfailurepolicy-swift.enum/raiseexception
url: https://developer.apple.com/documentation/foundation/nscoder/decodingfailurepolicy-swift.enum/raiseexception
kind: case
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSCoder.DecodingFailurePolicy.raiseException

*Case*

A failure policy that directs the coder to raise an exception.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case raiseException
```

## Discussion

With this policy, the [`NSCoder`](../../nscoder.md) raises an exception internally to propagate failure messages (and unwind the stack). In Objective-C, this exception can be transformed into an [`NSError`](../../nserror.md) via methods like [`decodeTopLevelObjectAndReturnError:`](../decodetoplevelobjectandreturnerror_~f4ec12.md)

## See Also

### Failure Policies

- [`NSCoder.DecodingFailurePolicy.setErrorAndReturn`](seterrorandreturn.md) — A failure policy that directs the coder to capture the failure as an error object.
