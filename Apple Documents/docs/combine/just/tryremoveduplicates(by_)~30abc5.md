---
title: "tryRemoveDuplicates(by:)"
path: /documentation/combine/just/tryremoveduplicates(by:)
url: https://developer.apple.com/documentation/combine/just/tryremoveduplicates(by:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# tryRemoveDuplicates(by:)

*Instance Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func tryRemoveDuplicates(by predicate: (Output, Output) throws -> Bool) -> Result<Output, any Error>.Publisher
```

## See Also

### Filtering elements

- [`filter(_:)`](filter(__)~1c174b.md)
- [`compactMap(_:)`](compactmap(__)~a27cf7.md)
- [`removeDuplicates()`](removeduplicates().md)
- [`removeDuplicates(by:)`](removeduplicates(by_)~678587.md)
- [`replaceEmpty(with:)`](replaceempty(with_)~143f47.md)
- [`replaceError(with:)`](replaceerror(with_)~d133b3.md)
