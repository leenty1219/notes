---
title: "dataTask(with:)"
path: /documentation/foundation/urlsession/datatask(with:)-7jpys
url: https://developer.apple.com/documentation/foundation/urlsession/datatask(with:)-7jpys
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dataTask(with:)

*Instance Method*

Creates a task that retrieves the contents of a URL based on the specified URL request object.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func dataTask(with request: URLRequest) -> URLSessionDataTask
```

## Parameters

- `request`: A URL request object that provides request-specific information such as the URL, cache policy, request type, and body data or body stream.

## Return Value

The new session data task.

## Discussion

By creating a task based on a request object, you can tune various aspects of the task’s behavior, including the cache policy and timeout interval.

After you create the task, you must start it by calling its [`resume()`](../urlsessiontask/resume().md) method.

## See Also

### Adding data tasks to a session

- [`dataTask(with:)`](datatask(with_)-10dy7~23d6c9.md) — Creates a task that retrieves the contents of the specified URL.
- [`dataTask(with:completionHandler:)`](datatask(with_completionhandler_)-52wk8~1102c4.md) — Creates a task that retrieves the contents of the specified URL, then calls a handler upon completion.
- [`dataTask(with:completionHandler:)`](datatask(with_completionhandler_)-e6xv~31e855.md) — Creates a task that retrieves the contents of a URL based on the specified URL request object, and calls a handler upon completion.
- [`URLSessionDataTask`](../urlsessiondatatask.md) — A URL session task that returns downloaded data directly to the app in memory.
- [`URLSessionDataDelegate`](../urlsessiondatadelegate.md) — A protocol that defines methods that URL session instances call on their delegates to handle task-level events specific to data and upload tasks.
