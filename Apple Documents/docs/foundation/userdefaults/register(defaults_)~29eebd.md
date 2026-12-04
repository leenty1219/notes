---
title: "register(defaults:)"
path: /documentation/foundation/userdefaults/register(defaults:)
url: https://developer.apple.com/documentation/foundation/userdefaults/register(defaults:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# register(defaults:)

*Instance Method*

Specifies the set of default settings and values to use as a fallback in cases where the app domain doesn’t have them.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func register(defaults registrationDictionary: [String : Any])
```

## Parameters

- `registrationDictionary`: The dictionary of key-value pairs that contain the default values for your app’s settings. Build this dictionary programmatically or load it from a property list resource file in your app’s bundle.

## Mentioned in

- [Accessing settings from your code](../accessing-settings-from-your-code.md)

## Discussion

Call this method shortly after launch to specify the default values for your app’s settings. This method assigns the key-value pairs you provide to the registration domain, which is typically the last domain in the search list. The registration domain is volatile, so you must register the set of default values each time your app launches.
