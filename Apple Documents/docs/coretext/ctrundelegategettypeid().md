---
title: "CTRunDelegateGetTypeID()"
path: /documentation/coretext/ctrundelegategettypeid()
url: https://developer.apple.com/documentation/coretext/ctrundelegategettypeid()
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTRunDelegateGetTypeID()

*Function*

Returns the type of CTRunDelegate objects.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTRunDelegateGetTypeID() -> CFTypeID
```

## Discussion

The return type is a Core Foundation type (CTType).

## See Also

### Getting Information About a Run Delegate

- [`CTRunDelegateGetRefCon(_:)`](ctrundelegategetrefcon(__)~b6425a.md) — Returns a run delegate’s “refCon” value.
