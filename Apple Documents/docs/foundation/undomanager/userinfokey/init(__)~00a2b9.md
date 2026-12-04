---
title: "init(_:)"
path: /documentation/foundation/undomanager/userinfokey/init(_:)
url: https://developer.apple.com/documentation/foundation/undomanager/userinfokey/init(_:)
kind: init
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(_:)

*Initializer*

Creates a user info key from the given string.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
init(_ rawValue: String)
```

## Parameters

- `rawValue`: The raw value string.

## Discussion

Don’t use this initializer. Instead, extend the [`UndoManager.UserInfoKey`](../userinfokey.md) namespace as follows:

```swift
extension UndoManager.UserInfoKey {
    static let icon: UndoManager.UserInfoKey = "icon"
}
```

## See Also

### Creating a user info key from a raw value

- [`init(rawValue:)`](init(rawvalue_)~856649.md)
