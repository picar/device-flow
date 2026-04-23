# Google OAuth2 Setup

## 1. Create a Google Cloud project

1. Go to [console.cloud.google.com](https://console.cloud.google.com)
2. Click the project selector at the top → **New Project**
3. Give it a name and click **Create**

## 2. Enable the required API

1. In the left menu go to **APIs & Services → Library**
2. Search for **Google Identity** (or simply leave defaults — the OAuth token endpoint is always available)
3. No additional API needs to be enabled for basic identity (`openid email profile`)

## 3. Configure the OAuth consent screen

1. Go to **APIs & Services → OAuth consent screen**
2. Choose **External** (allows any Google account) and click **Create**
3. Fill in the required fields:
   - **App name** — e.g. `device-flow-cli`
   - **User support email** — your email
   - **Developer contact email** — your email
4. Click **Save and Continue** through Scopes and Test users (defaults are fine for testing)
5. Click **Back to Dashboard**

> While the app is in **Testing** status only accounts you add under **Test users** can authenticate. To allow any Google account, publish the app (click **Publish App**) — for a personal CLI tool, staying in Testing and adding your own account is sufficient.

## 4. Create OAuth2 credentials

1. Go to **APIs & Services → Credentials**
2. Click **+ Create Credentials → OAuth client ID**
3. For **Application type** choose **TVs and Limited Input devices**
4. Give it a name (e.g. `device-flow-cli`) and click **Create**
5. Copy the **Client ID** and **Client secret** — you will need both

## 5. Run the CLI

```bash
cargo run -- \
  --client-id YOUR_CLIENT_ID \
  --client-secret YOUR_CLIENT_SECRET
```

Or export them once and omit the flags:

```bash
export GOOGLE_CLIENT_ID=YOUR_CLIENT_ID
export GOOGLE_CLIENT_SECRET=YOUR_CLIENT_SECRET
cargo run
```

The tool will print a URL (`https://www.google.com/device`) and a short code. Open the URL in any browser, enter the code, and approve the consent screen. The decoded JWT claims and raw `id_token` will be printed to the terminal.
