---
title: "execute(withAppleEvent:completionHandler:)"
path: /documentation/foundation/nsuserapplescripttask/execute(withappleevent:completionhandler:)
url: https://developer.apple.com/documentation/foundation/nsuserapplescripttask/execute(withappleevent:completionhandler:)
kind: method
module: Foundation
platforms: "macOS 10.8+"
---

# execute(withAppleEvent:completionHandler:)

*Instance Method*

Execute the AppleScript script by sending it the specified Apple event.

**Availability:** macOS 10.8+

```swift
func execute(withAppleEvent event: NSAppleEventDescriptor?, completionHandler handler: NSUserAppleScriptTask.CompletionHandler? = nil)
```
*Platforms: macOS*

```swift
func execute(withAppleEvent event: NSAppleEventDescriptor?) async throws -> NSAppleEventDescriptor
```
*Platforms: macOS*

## Parameters

- `event`: The Apple event.
- `handler`: The completion handler Block that returns the result or an error. See [`NSUserAppleScriptTask.CompletionHandler`](completionhandler.md).

## Discussion

Pass `nil` as `event` to execute the script’s default “run” handler.

This method should be invoked no more than once for a given instance of the class.

If the script completed normally, the completion handler’s `error` parameter will be `nil`.

## See Also

### Related Documentation

- [`init(url:)`](../nsuserscripttask/init(url_)-2qgls~e8bb11.md) — Return a user script task instance given a URL for a script file.
