---
title: "isValid(within:)"
path: /documentation/foundation/attributedstring/index/isvalid(within:)-6wjr6
url: https://developer.apple.com/documentation/foundation/attributedstring/index/isvalid(within:)-6wjr6
kind: method
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# isValid(within:)

*Instance Method*

Indicates whether the index is valid for use with the provided discontiguous attributed string.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func isValid(within text: DiscontiguousAttributedSubstring) -> Bool
```

## Parameters

- `text`: A discontiguous attributed string used to validate the index.

## Return Value

`true` when the index is valid for use with the provided discontiguous attributed string; otherwise, false. An index is valid if it is both within the bounds of the discontiguous attributed string and was produced from the provided string without any intermediate mutations.
