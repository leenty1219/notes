---
title: "SetFocusFilterIntentError.missingParameterValue"
path: /documentation/appintents/setfocusfilterintenterror/missingparametervalue
url: https://developer.apple.com/documentation/appintents/setfocusfilterintenterror/missingparametervalue
kind: case
module: App Intents
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS, watchOS 9.4+"
---

# SetFocusFilterIntentError.missingParameterValue

*Case*

An error indicating that the intent has an invalid parameter value.

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS, watchOS 9.4+

```swift
case missingParameterValue
```

## Discussion

For example, an intent has a non-optional parameter but it doesn’t have a default value.

## See Also

### Getting the error codes

- [`SetFocusFilterIntentError.notFound`](notfound.md)
