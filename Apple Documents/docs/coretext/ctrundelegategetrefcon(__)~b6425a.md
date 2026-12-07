---
title: "CTRunDelegateGetRefCon(_:)"
path: /documentation/coretext/ctrundelegategetrefcon(_:)
url: https://developer.apple.com/documentation/coretext/ctrundelegategetrefcon(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTRunDelegateGetRefCon(_:)

*Function*

Returns a run delegate’s “refCon” value.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTRunDelegateGetRefCon(_ runDelegate: CTRunDelegate) -> UnsafeMutableRawPointer
```

## Parameters

- `runDelegate`: The run delegate object being queried.

## Return Value

A constant value associated with the run delegate as an identifier.

## Discussion

The run delegate object was created with the returned “refCon” value.

## See Also

### Getting Information About a Run Delegate

- [`CTRunDelegateGetTypeID()`](ctrundelegategettypeid().md) — Returns the type of CTRunDelegate objects.
