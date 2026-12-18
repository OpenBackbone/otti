# otti-agent

Agent that reports one host's nodes to an Otti server.

## Configuration

Copy `config.example.yaml` to `/etc/otti/agent.yaml` on Linux or
`/usr/local/etc/otti/agent.yaml` on macOS and replace the synthetic server URL,
name and join token. The configuration schema is in `config.schema.json`.

```yaml
format: 1
server_url: https://otti.example.test
name: host-a
state_dir: /var/lib/otti-agent
join_token: otti_<id>_<secret>
```

## Enrollment

Create a single-use join token with an admin token on the server, put it in the
agent config as `join_token`, then start the agent once. On first start it
exchanges the join token for a collect token stored with mode `0600` in
`<state_dir>/collect.token`; later starts reuse that file.

```sh
otti-agent --config /etc/otti/agent.yaml
```

## Service units

- Linux (systemd): install `units/otti-agent.service` as
  `/etc/systemd/system/otti-agent.service`.
- macOS (launchd): install
  `units/io.openbackbone.otti-agent.plist` as
  `/Library/LaunchDaemons/io.openbackbone.otti-agent.plist`.

Both units run the agent as root and send `SIGTERM` for a clean shutdown.

## Install
<!-- TODO: agent install steps and release artifacts -->

## Service units details
<!-- TODO: service unit details for systemd and launchd -->

## Permissions and state directories
<!-- TODO: permissions, state directory layout and token file locations -->

## Upgrade
<!-- TODO: agent upgrade procedure -->
