# 03: Redirect-first update check, cache, and rate-limit cooldown

**What to build:** Checking for an App update first asks GitHub's latest-release redirect for the version tag without calling the API, and only calls the API when a newer release needs its asset details or the redirect gives no usable tag. Successful checks are cached in the updater state file for five minutes, with a rate-limit cooldown stored across restarts. While GitHub is limiting API calls, the card says "GitHub is temporarily limiting update checks. Try again later." and keeps Open release page available.

**Blocked by:** 01 (Updates card states, digest gate, and Install wording), 02 (Post-update toast with last_run_version)

**Status:** ready-for-human

- [x] The redirect request asks the latest-release URL without following redirects and reads the tag from Location; a tag equal to or older than the running version is UpToDate without calling the API, and a newer tag needs the API for asset details
- [x] If the redirect gives no parseable tag, the check falls back to the API
- [x] The updater state file also holds the latest release data, check time, and retry time; it stores release data rather than an UpToDate or Available phase, and every read compares the cached release with the running version; state files that still contain a removed `etag` field load normally
- [x] A repeat check within five minutes reuses a successful cached result without a network call; failed checks are not cached
- [x] A failed download or failed digest verification clears the cached release so the next check fetches fresh data
- [x] API requests send User-Agent and GitHub JSON Accept, and a successful 200 stores the release data and check time; no If-None-Match or 304 handling is used
- [x] The retry time blocks only API calls and never the redirect check; a newer version that still needs the API before the retry time shows the rate-limit error with Open release page
- [x] Rate-limited 403 and 429 responses set the retry time from Retry-After, or from X-RateLimit-Reset when X-RateLimit-Remaining is zero, otherwise at least one minute; a non-rate-limit 403 shows a normal check error
- [x] Rate-limit subtitle is "GitHub is temporarily limiting update checks. Try again later." with no countdown, and the button is disabled only while a check is in flight
- [x] Unit tests cover redirect tag parsing, fallback to API, cache reuse within five minutes, stale behavior, cache not reused when checked_at is in the future, legacy state files with an etag field, cache clearing after download or digest failure, all rate-limit header cases, non-rate-limit 403, and retry blocking only the API
- [x] A real GitHub redirect and rate-limit check are named as manual checks

Manual checks still pending: on a release build, confirm the real GitHub redirect check reaches the Updates card and observe the rate-limit subtitle and Open release page while GitHub API calls are limited. The real redirect Location format was checked with `curl -sI` and returns the expected `/releases/tag/v0.1.1` path.
