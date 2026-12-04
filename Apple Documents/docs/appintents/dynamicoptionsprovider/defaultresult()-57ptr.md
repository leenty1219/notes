---
title: "defaultResult()"
path: /documentation/appintents/dynamicoptionsprovider/defaultresult()-57ptr
url: https://developer.apple.com/documentation/appintents/dynamicoptionsprovider/defaultresult()-57ptr
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# defaultResult()

*Instance Method*

The default value for parameters using this provider when no value is provided by the user.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
func defaultResult() async -> Self.DefaultValue?
```

## Discussion

Either a single value or an array of values may be provided. If an array is provided and the parameter requires a single value, only the first element of the array is used.
