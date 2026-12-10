# Mail Setup

## Personal gmail

```sh
cargo run -- task utility:preference-add-mail-server
```

Use these values:
- SMTP host: smtp.gmail.com
- SMTP port: 587 (STARTTLS) or 465 (implicit TLS)
- Use TLS: y
- Sender name: e.g. SIA Kampus
- Sender mail address: youraccount@gmail.com (or your Google Workspace email)
- SMTP user: youraccount@gmail.com
- SMTP password: a Google App Password (16 characters, not your normal Google password)

### env file

If configuring via .env instead
In EmailConfig::from_env, smtp_secure is hard-coded to smtp_port == 465 (line 57). Because of that, .env must use port 465 (port 587 from .env would disable TLS and Gmail will reject it):

```env
SMTP_HOST=smtp.gmail.com
SMTP_PORT=465
SMTP_USER=youraccount@gmail.com
SMTP_PASSWORD=xxxx xxxx xxxx xxxx
SMTP_FROM_EMAIL=youraccount@gmail.com
SMTP_FROM_NAME=SIA Kampus
```

### Important Gmail Requirements & Limits
- App Password required: Google blocks regular account passwords over SMTP. Enable 2-Step Verification on the Google account and generate an App Password under Google Account → Security → App passwords.
- From address: Must match SMTP_USER (or a verified “Send mail as” alias in Gmail), otherwise Gmail rewrites it to the authenticated address.
- Daily quota: ~500 emails/day for personal @gmail.com accounts and ~2,000/day for Google Workspace accounts.


## Institution gmail

Yes, a Google Workspace account like bendo01@tritunas.ac.id works with the existing mail sender (send_email).
You have two options:

### Option 1: Standard Gmail SMTP with App Password (Simplest)
- Make sure 2-Step Verification is enabled on bendo01@tritunas.ac.id (note: your Google Workspace Admin Console must allow 2SV/App Passwords for your user/OU).
- Create a 16-character App Password at https://myaccount.google.com/apppasswords.
- Save it in preference.mail_servers using utility:preference-add-mail-server (make sure APP_ENCRYPTION_KEY is set in .env):

```sh
cargo run -- task utility:preference-add-mail-server
```

- SMTP host: smtp.gmail.com
- SMTP port: 587 (or 465)
- Use TLS: y
- Sender name: e.g. SIA Tri Tunas
- Sender mail address: bendo01@tritunas.ac.id
- SMTP user: bendo01@tritunas.ac.id
- SMTP password: <16-char App Password>
- Daily sending limit: up to 2,000 emails/day for Google Workspace accounts.
- If using .env instead of the DB task, use port 465 (since EmailConfig::from_env only enables TLS for port 465).

### Option 2: Google Workspace SMTP Relay (Recommended for Production)

If you have Google Workspace Admin access for tritunas.ac.id, you can enable SMTP relay service in Admin Console → Apps → Google Workspace → Gmail → Routing → SMTP relay service:
- SMTP host: smtp-relay.gmail.com
- SMTP port: 587 (with Use TLS: y) or 465
- Allows sending as a role address like noreply@tritunas.ac.id (without tying it to your personal bendo01 mailbox), supports IP whitelisting or SMTP auth, and provides higher daily quotas.

### Deliverability Note
Make sure tritunas.ac.id DNS has Google’s SPF (include:_spf.google.com), DKIM (enabled in Google Admin Console), and DMARC records so verification and password-reset emails do not land in spam.

## To create a Google App Password for a personal @gmail.com account:

### Step 1: Turn on 2-Step Verification (Required)
- Google only allows App Passwords if 2-Step Verification is enabled.
- Go to https://myaccount.google.com/security.
- Under How you sign in to Google, click 2-Step Verification.
- Follow the prompts to turn it on (using your phone, authenticator app, or passkey).

### Step 2: Generate the App Password
- Go directly to https://myaccount.google.com/apppasswords (or search “App passwords” in the search bar at the top of https://myaccount.google.com).
- Enter an app name (for example: XSIA Server).
- Click Create.
- Google will show a 16-character password (in 4 groups of 4 letters, e.g. abcd efgh ijkl mnop).
- Copy it immediately (you can remove the spaces — e.g. abcdefghijklmnop) because Google will not show it again after you close the dialog.

### Step 3: Configure it in server/
Run utility:preference-add-mail-server:
```
cargo run -- task utility:preference-add-mail-server
```
Enter:
- SMTP host: smtp.gmail.com
- SMTP port: 587 (or 465)
- Use TLS: y
- Sender name: e.g. SIA Kampus
- Sender mail address: yourname@gmail.com
- SMTP user: yourname@gmail.com
- SMTP password: paste the 16-character App Password (without spaces)

(If you don’t see “App passwords”, make sure 2-Step Verification is turned on and that the account isn’t enrolled in Google’s Advanced Protection Program, which disables App Passwords.)

### APP
name XSIA Server

app password: yfkm eoaj ndxp dpqm
app password no space: yfkmeoajndxpdpqm
