---
title: "failWithError(_:)"
path: /documentation/foundation/nscoder/failwitherror(_:)
url: https://developer.apple.com/documentation/foundation/nscoder/failwitherror(_:)
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# failWithError(_:)

*Instance Method*

Signals to this coder that the decode operation has failed.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func failWithError(_ error: any Error)
```

## Parameters

- `error`: An error that indicates why decoding failed.

## Discussion

Typically, you call this method in your [`init(coder:)`](../nscoding/init(coder_)~4dd5ba.md) implementation. You should set the error when you detect problems such as lack of secure coding, data corruption, or a domain validation failure.

This method is only meaningful to call for decodes.

The effect of calling this method depends on the value of [`decodingFailurePolicy`](decodingfailurepolicy-swift.property.md), as follows:

- If the policy is [`NSCoder.DecodingFailurePolicy.raiseException`](decodingfailurepolicy-swift.enum/raiseexception.md), calling this method throws an exception immediately. Swift code cannot catch this kind of exception.
- If the policy is [`NSCoder.DecodingFailurePolicy.setErrorAndReturn`](decodingfailurepolicy-swift.enum/seterrorandreturn.md), calling this method sets the error property once per call to one of the `decode` methods. Calling it repeatedly has no effect until the call stack unwinds to one of these methods’ entry points.

## See Also

### Managing Decode Errors

- [`error`](error.md) — An error in the top-level encode.
