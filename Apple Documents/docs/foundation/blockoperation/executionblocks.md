---
title: "executionBlocks"
path: /documentation/foundation/blockoperation/executionblocks
url: https://developer.apple.com/documentation/foundation/blockoperation/executionblocks
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# executionBlocks

*Instance Property*

The blocks associated with the receiver.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var executionBlocks: [@Sendable () -> Void] { get }
```

## Discussion

The blocks in this array are copies of those originally added using the [`addExecutionBlock(_:)`](addexecutionblock(__)~ff7f05.md) method.

## See Also

### Managing the Blocks in the Operation

- [`init(block:)`](init(block_)~91af9b.md) — Creates and returns an `NSBlockOperation` object and adds the specified block to it.
- [`addExecutionBlock(_:)`](addexecutionblock(__)~ff7f05.md) — Adds the specified block to the receiver’s list of blocks to perform.
