---
title: "attributedStyle"
path: /documentation/foundation/date/verbatimformatstyle/attributedstyle
url: https://developer.apple.com/documentation/foundation/date/verbatimformatstyle/attributedstyle
kind: property
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# attributedStyle

*Instance Property*

Return the type preserving attributed variant of this style.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
var attributedStyle: Date.VerbatimFormatStyle.Attributed { get }
```

## Discussion

This style attributes the formatted date with the `AttributeScopes.FoundationAttributes.DateFormatFieldAttribute`.
