# Sauron (for POE2)
> First ever project in Rust, wanted to start with something simple:
> - HTTP requests and responses
> - File handling
> - Language-specific approach to concepts/syntax
>   - *data types*
>   - *error handling*
>   - *abstraction*
>   - *ownership*

Monitors in-game currency stock and sends a notification to pushover (mobile device platform)

Project will likely remain unfinished, or become unmaintained upon completion

# Generating an access token for POE2
CMD:
```
curl -X POST "https://www.pathofexile.com/oauth/token?client_id={}&client_secret={}&grant_type={}&scope={}" ^
  -H "Content-Type: application/x-www-form-urlencoded" ^
  -H "User-Agent: OAuth {client id}/{app version} (contact: {email}) {optional comments}"
```