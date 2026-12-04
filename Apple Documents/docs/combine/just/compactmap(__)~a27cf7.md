---
title: "compactMap(_:)"
path: /documentation/combine/just/compactmap(_:)
url: https://developer.apple.com/documentation/combine/just/compactmap(_:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# compactMap(_:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func compactMap<T>(_ transform: (Output) -> T?) -> Optional<T>.Publisher
```

## See Also

### Filtering elements

- [`filter(_:)`](filter(__)~1c174b.md)
- [`removeDuplicates()`](removeduplicates().md)
- [`removeDuplicates(by:)`](removeduplicates(by_)~678587.md)
- [`tryRemoveDuplicates(by:)`](tryremoveduplicates(by_)~30abc5.md)
- [`replaceEmpty(with:)`](replaceempty(with_)~143f47.md)
- [`replaceError(with:)`](replaceerror(with_)~d133b3.md)
