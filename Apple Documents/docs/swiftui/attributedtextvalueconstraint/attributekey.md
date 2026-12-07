---
title: "AttributeKey"
path: /documentation/swiftui/attributedtextvalueconstraint/attributekey
url: https://developer.apple.com/documentation/swiftui/attributedtextvalueconstraint/attributekey
kind: associatedtype
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# AttributeKey

*Associated Type*

The attribute constrained by this constraint.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
associatedtype AttributeKey : AttributedStringKey where Self.AttributeKey.Value : Sendable
```

## Discussion

> **Note**
>
> This attribute must always be part of the associated `Scope`.
