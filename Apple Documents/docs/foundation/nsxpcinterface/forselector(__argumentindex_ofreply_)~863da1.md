---
title: "forSelector(_:argumentIndex:ofReply:)"
path: /documentation/foundation/nsxpcinterface/forselector(_:argumentindex:ofreply:)
url: https://developer.apple.com/documentation/foundation/nsxpcinterface/forselector(_:argumentindex:ofreply:)
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# forSelector(_:argumentIndex:ofReply:)

*Instance Method*

Returns the interface previously set for the specified selector and parameter.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func forSelector(_ sel: Selector, argumentIndex arg: Int, ofReply: Bool) -> NSXPCInterface?
```

## Parameters

- `sel`: Specifies which method in the protocol you want information about.
- `arg`: Specifies the position (starting at index 0) of the parameter for which you want to obtain the current interface. This may be either the position of a parameter in the method itself or the position in its reply block.
- `ofReply`: Pass [`true`](../../swift/true.md) if `arg` is an index into the parameters of the reply block, or [`false`](../../swift/false.md) if it is an index into the parameters of the method itself.

## Discussion

See [`setInterface(_:for:argumentIndex:ofReply:)`](setinterface(__for_argumentindex_ofreply_)~67b99a.md) for more explanation.
