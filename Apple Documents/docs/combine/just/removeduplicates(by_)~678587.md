---
title: "removeDuplicates(by:)"
path: /documentation/combine/just/removeduplicates(by:)
url: https://developer.apple.com/documentation/combine/just/removeduplicates(by:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# removeDuplicates(by:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func removeDuplicates(by predicate: (Output, Output) -> Bool) -> Just<Output>
```

## See Also

### Filtering elements

- [`filter(_:)`](filter(__)~1c174b.md)
- [`compactMap(_:)`](compactmap(__)~a27cf7.md)
- [`removeDuplicates()`](removeduplicates().md)
- [`tryRemoveDuplicates(by:)`](tryremoveduplicates(by_)~30abc5.md)
- [`replaceEmpty(with:)`](replaceempty(with_)~143f47.md)
- [`replaceError(with:)`](replaceerror(with_)~d133b3.md)
