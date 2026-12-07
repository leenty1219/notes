---
title: "filter(_:)"
path: /documentation/combine/just/filter(_:)
url: https://developer.apple.com/documentation/combine/just/filter(_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# filter(_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func filter(_ isIncluded: (Output) -> Bool) -> Optional<Output>.Publisher
```

## See Also

### Filtering elements

- [`compactMap(_:)`](compactmap(__)~a27cf7.md)
- [`removeDuplicates()`](removeduplicates().md)
- [`removeDuplicates(by:)`](removeduplicates(by_)~678587.md)
- [`tryRemoveDuplicates(by:)`](tryremoveduplicates(by_)~30abc5.md)
- [`replaceEmpty(with:)`](replaceempty(with_)~143f47.md)
- [`replaceError(with:)`](replaceerror(with_)~d133b3.md)
