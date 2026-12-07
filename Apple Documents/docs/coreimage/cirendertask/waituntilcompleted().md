---
title: "waitUntilCompleted()"
path: /documentation/coreimage/cirendertask/waituntilcompleted()
url: https://developer.apple.com/documentation/coreimage/cirendertask/waituntilcompleted()
kind: method
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# waitUntilCompleted()

*Instance Method*

Waits until the [`CIRenderTask`](../cirendertask.md) finishes and returns.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
func waitUntilCompleted() throws -> CIRenderInfo
```

## Discussion

Synchronously blocks execution until the [`CIRenderTask`](../cirendertask.md) either completes or fails (with error).  Calling this method after [`startTask(toRender:to:)`](../cicontext/starttask(torender_to_)~758001.md) or [`startTask(toRender:from:to:at:)`](../cicontext/starttask(torender_from_to_at_)~2d92bc.md) makes the render task behave synchronously, as if the CPU and GPU were operating as a single unit.
