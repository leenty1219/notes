---
title: "init(_:strategy:)"
path: /documentation/foundation/datecomponents/init(_:strategy:)-62hv8
url: https://developer.apple.com/documentation/foundation/datecomponents/init(_:strategy:)-62hv8
kind: init
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(_:strategy:)

*Initializer*

Creates a new `DateComponents` by parsing the given string representation.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init<T, Value>(_ value: Value, strategy: T) throws where T : ParseStrategy, Value : StringProtocol, T.ParseInput == String, T.ParseOutput == DateComponents
```
