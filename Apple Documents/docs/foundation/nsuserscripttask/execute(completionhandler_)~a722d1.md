---
title: "execute(completionHandler:)"
path: /documentation/foundation/nsuserscripttask/execute(completionhandler:)
url: https://developer.apple.com/documentation/foundation/nsuserscripttask/execute(completionhandler:)
kind: method
module: Foundation
platforms: "macOS 10.8+"
---

# execute(completionHandler:)

*Instance Method*

Executes the script with no input and ignoring any result.

**Availability:** macOS 10.8+

```swift
func execute(completionHandler handler: NSUserScriptTask.CompletionHandler? = nil)
```
*Platforms: macOS*

```swift
func execute() async throws
```
*Platforms: macOS*

## Parameters

- `handler`: The completion handler Block that returns the result or an error. See [`NSUserScriptTask.CompletionHandler`](completionhandler.md).

## Discussion

This method should be invoked no more than once for a given instance of the class.

If the script completed normally, the completion handler’s `error` parameter will be `nil`.

## See Also

### Related Documentation

- [`init(url:)`](init(url_)-2qgls~e8bb11.md) — Return a user script task instance given a URL for a script file.
