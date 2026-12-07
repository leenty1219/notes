---
title: "execute(withInput:completionHandler:)"
path: /documentation/foundation/nsuserautomatortask/execute(withinput:completionhandler:)
url: https://developer.apple.com/documentation/foundation/nsuserautomatortask/execute(withinput:completionhandler:)
kind: method
module: Foundation
platforms: "macOS 10.8+"
---

# execute(withInput:completionHandler:)

*Instance Method*

Execute the Automator workflow by providing it as securely coded input.

**Availability:** macOS 10.8+

```swift
func execute(withInput input: (any NSSecureCoding)?, completionHandler handler: NSUserAutomatorTask.CompletionHandler? = nil)
```
*Platforms: macOS*

```swift
func execute(withInput input: (any NSSecureCoding)?) async throws -> Any
```
*Platforms: macOS*

## Parameters

- `input`: The automator task.
- `handler`: The completion handler Block that returns the result or an error. See [`NSUserAutomatorTask.CompletionHandler`](completionhandler.md).

## Discussion

The Automator workflow will execute using the [`variables`](variables.md) property values.

This method should be invoked no more than once for a given instance of the class.

If the script completed normally, the completion handler’s `error` parameter will be `nil`.

## See Also

### Related Documentation

- [`init(url:)`](../nsuserscripttask/init(url_)-2qgls~e8bb11.md) — Return a user script task instance given a URL for a script file.

### Executing Automator Tasks

- [`variables`](variables.md) — The variables required by the Automator workflow.
