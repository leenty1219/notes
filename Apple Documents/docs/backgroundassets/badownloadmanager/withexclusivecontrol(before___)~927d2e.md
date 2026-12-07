---
title: "withExclusiveControl(before:_:)"
path: /documentation/backgroundassets/badownloadmanager/withexclusivecontrol(before:_:)
url: https://developer.apple.com/documentation/backgroundassets/badownloadmanager/withexclusivecontrol(before:_:)
kind: method
module: Background Assets
platforms: "iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+"
---

# withExclusiveControl(before:_:)

*Instance Method*

Attempts to acquire immediate, exclusive control over the download manager before the specified date.

**Availability:** iOS 16.1+, iPadOS 16.1+, Mac Catalyst 16.1+, macOS 13.0+, tvOS 18.4+, visionOS 2.4+

```swift
@backDeployed(before: iOS 27, macOS 27, tvOS 27, visionOS 27)
final func withExclusiveControl<ReturnType>(before date: Date, _ body: @escaping () throws -> sending ReturnType) async throws -> sending ReturnType
```

## Parameters

- `date`: The date before which to acquire exclusive control over the download manager.
- `body`: A closure to execute with exclusive control over the download manager. Once the closure returns or throws, you lose exclusive control.

## Return Value

`body`’s return value.

## Discussion

To avoid races between your main app and your downloader extension, perform operations on the download manager—*e.g.*, fetching current downloads, scheduling new downloads, *etc.*—while maintaining exclusive control over it. Use this method instead of [`withExclusiveControl(_:)`](withexclusivecontrol(__)-1rf9w~22c3d7.md) to enforce that the attempt to acquire exclusive control fail if the system can’t fulfill it before a particular date. Unlike [`withExclusiveControl(beforeDate:perform:)`](withexclusivecontrol(beforedate_perform_)~bf5f2c.md), this method waits for exclusive control to be acquired and then relinquished before it returns.

> **Throws**
>
> When `body` throws or when exclusive control over the download manager can’t be acquired before `date`.
