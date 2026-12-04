---
title: "subscript(_:)"
path: /documentation/foundation/attributedstring/subscript(_:)-2yypq
url: https://developer.apple.com/documentation/foundation/attributedstring/subscript(_:)-2yypq
kind: subscript
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# subscript(_:)

*Instance Subscript*

Obtain the discontiguous substring of a selection.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
subscript(selection: AttributedTextSelection) -> DiscontiguousAttributedSubstring { get }
```

## Overview

In the case of an insertion point, this substring is empty. Otherwise, the substring contains all selected characters.
