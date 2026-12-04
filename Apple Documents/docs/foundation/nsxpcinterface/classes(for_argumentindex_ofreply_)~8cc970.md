---
title: "classes(for:argumentIndex:ofReply:)"
path: /documentation/foundation/nsxpcinterface/classes(for:argumentindex:ofreply:)
url: https://developer.apple.com/documentation/foundation/nsxpcinterface/classes(for:argumentindex:ofreply:)
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# classes(for:argumentIndex:ofReply:)

*Instance Method*

Returns the current list of allowed classes that can appear within the specified collection object argument to the specified method.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func classes(for sel: Selector, argumentIndex arg: Int, ofReply: Bool) -> Set<AnyHashable>
```

## Parameters

- `sel`: Specifies which method in the protocol you want information about.
- `arg`: Specifies the position (starting at index 0) of the parameter for which you want to obtain the current set of allowed classes. This may be either the position of a parameter in the method itself or the position in its reply block.
- `ofReply`: Pass [`true`](../../swift/true.md) if `arg` is an index into the parameters of the reply block, or [`false`](../../swift/false.md) if it is an index into the parameters of the method itself.

## Discussion

See [`setClasses(_:for:argumentIndex:ofReply:)`](setclasses(__for_argumentindex_ofreply_)~23394e.md) for more explanation.

## See Also

### Related Documentation

- [Daemons and Services Programming Guide](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPSystemStartup/Chapters/Introduction.html#//apple_ref/doc/uid/10000172i)
