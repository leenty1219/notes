---
title: "needsValueError(_:)"
path: /documentation/appintents/intentparametercontext/needsvalueerror(_:)
url: https://developer.apple.com/documentation/appintents/intentparametercontext/needsvalueerror(_:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# needsValueError(_:)

*Instance Method*

Returns a `restartPerform` error with context to request a value from the user for this parameter and re-perform the intent with the new value.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
func needsValueError(_ dialog: IntentDialog? = nil) -> AppIntentError
```

## Parameters

- `dialog`: A custom dialog that may be used when prompting the user for the value

## Return Value

An error that should be thrown within the intent `perform()` method.
