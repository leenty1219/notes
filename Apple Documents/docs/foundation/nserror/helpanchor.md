---
title: "helpAnchor"
path: /documentation/foundation/nserror/helpanchor
url: https://developer.apple.com/documentation/foundation/nserror/helpanchor
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# helpAnchor

*Instance Property*

A string to display in response to an alert panel help anchor button being pressed.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var helpAnchor: String? { get }
```

## Discussion

The object in the user info dictionary for the key [`NSHelpAnchorErrorKey`](../nshelpanchorerrorkey.md). If the user info dictionary doesn’t contain a value for [`NSHelpAnchorErrorKey`](../nshelpanchorerrorkey.md), this property is `nil`.

If this property is non-`nil` for an error being presented by [`init(error:)`](../../appkit/nsalert/init(error_)~7dafa1.md), the alert panel will include a help anchor button that can display this string.
