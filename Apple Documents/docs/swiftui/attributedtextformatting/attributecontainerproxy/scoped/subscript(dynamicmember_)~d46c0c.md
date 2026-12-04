---
title: "subscript(dynamicMember:)"
path: /documentation/swiftui/attributedtextformatting/attributecontainerproxy/scoped/subscript(dynamicmember:)
url: https://developer.apple.com/documentation/swiftui/attributedtextformatting/attributecontainerproxy/scoped/subscript(dynamicmember:)
kind: subscript
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# subscript(dynamicMember:)

*Instance Subscript*

Access the value of the attribute to constrain.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
subscript(dynamicMember keyPath: KeyPath<Subscope, Attribute>) -> Attribute.Value? { get set }
```

## Overview

For details on how attribute value constraining works, refer to [`constrain(_:)`](../../../attributedtextvalueconstraint/constrain(__)~55158b.md).
