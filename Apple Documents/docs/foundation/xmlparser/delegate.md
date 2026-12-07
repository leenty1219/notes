---
title: "delegate"
path: /documentation/foundation/xmlparser/delegate
url: https://developer.apple.com/documentation/foundation/xmlparser/delegate
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# delegate

*Instance Property*

A delegate object that receives messages about the parsing process.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
unowned(unsafe) var delegate: (any XMLParserDelegate)? { get set }
```

## Discussion

For methods to be implemented by the delegate, see [`XMLParserDelegate`](../xmlparserdelegate.md).
