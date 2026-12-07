---
title: "requestValue(_:)"
path: /documentation/appintents/intentparametercontext/requestvalue(_:)
url: https://developer.apple.com/documentation/appintents/intentparametercontext/requestvalue(_:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# requestValue(_:)

*Instance Method*

Request a value from the user for this parameter.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
func requestValue(_ dialog: IntentDialog? = nil) async throws -> Value.ValueType
```

## Parameters

- `dialog`: A custom dialog that may be used when prompting the user for the value

## Return Value

The value supplied by the user
