---
title: "withNameUpdating"
path: /documentation/foundation/filewrapper/writingoptions/withnameupdating
url: https://developer.apple.com/documentation/foundation/filewrapper/writingoptions/withnameupdating
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# withNameUpdating

*Type Property*

Whether descendant file wrappers’[`filename`](../filename.md) properties are set if the writing succeeds.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var withNameUpdating: FileWrapper.WritingOptions { get }
```

## Discussion

This option is necessary when your application passes a URL in the `originalContentsURL` parameter to the [`write(to:options:originalContentsURL:)`](../write(to_options_originalcontentsurl_)~417af5.md) method. Without using this option (and reusing child file wrappers properly), subsequent invocations of [`write(to:options:originalContentsURL:)`](../write(to_options_originalcontentsurl_)~417af5.md) would not be able to reliably create hard links in a new file package, because the record of names in the old file package would be out of date.

## See Also

### Constants

- [`atomic`](atomic.md) — Whether writing is done atomically.
