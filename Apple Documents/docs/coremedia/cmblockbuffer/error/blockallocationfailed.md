---
title: "blockAllocationFailed"
path: /documentation/coremedia/cmblockbuffer/error/blockallocationfailed
url: https://developer.apple.com/documentation/coremedia/cmblockbuffer/error/blockallocationfailed
kind: property
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# blockAllocationFailed

*Type Property*

An error that indicates you specified an invalid allocation block.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static let blockAllocationFailed: NSError
```

## See Also

### Errors

- [`badCustomBlockSource`](badcustomblocksource.md) — An error that indicates an attempt to create a block buffer without a valid source.
- [`badLengthParameter`](badlengthparameter.md) — An error that indicates you called a function with an invalid length parameter.
- [`badOffsetParameter`](badoffsetparameter.md) — An error that indicates you called a function with offset value is out of range.
- [`badPointerParameter`](badpointerparameter.md) — An error that indicates a parameter is invalid.
- [`emptyBlockBuffer`](emptyblockbuffer.md) — An error that indicates you passed an empty block buffer to a function.
- [`insufficientSpace`](insufficientspace.md) — An error that indicates there’s insufficient space to perform the operation.
- [`structureAllocationFailed`](structureallocationfailed.md) — An error that indicates the allocation of a structure failed.
- [`unallocatedBlock`](unallocatedblock.md) — An error that indicates a function encountered an unallocated block of memory.
