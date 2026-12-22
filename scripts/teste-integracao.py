"""Run by teste-integracao.sh, inside the isolated session."""
import json, os, socket, subprocess, sys, time

BIN, GUI_TEST = sys.argv[1], sys.argv[2]
assert os.environ.get("SINTONIA_ISOLATED"), "run scripts/teste-integracao.sh"
RUN, HOME = os.environ["XDG_RUNTIME_DIR"], os.environ["HOME"]
HEADSET = "usb-SteelSeries_Arctis_Nova_7-00"
QUIET = dict(stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
procs, failures = [], []


def start(*cmd, **kw):
    p = subprocess.Popen(cmd, **(QUIET | kw))
    procs.append(p)
    return p


def out(*cmd):
    return subprocess.run(cmd, capture_output=True, text=True).stdout.strip()


def call(cmd, **args):
    with socket.socket(socket.AF_UNIX) as s:
        s.settimeout(30)
        s.connect(f"{RUN}/sintonia.sock")
        s.sendall((json.dumps({"cmd": cmd, **args}) + "\n").encode())
        return json.loads(s.makefile().readline())


def wait(what, test, seconds=20):
    end = time.time() + seconds
    while time.time() < end:
        try:
            if test():
                return True
        except (OSError, ValueError):
            pass
        time.sleep(0.2)
    return False


def need(what, test, seconds=20):
    if not wait(what, test, seconds):
        sys.exit(f"setup failed: {what}")


def check(name, ok):
    print(("ok    " if ok else "FAIL  ") + name, flush=True)
    if not ok:
        failures.append(name)


def node(name, cls):
    out("pw-cli", "create-node", "adapter",
        "{ factory.name = support.null-audio-sink node.name = \"%s\" media.class = %s "
        "object.linger = true audio.position = [ FL FR ] }" % (name, cls))


def play(app):
    """A silent app; returns its process."""
    return start("pacat", "--playback", "--raw", f"--client-name={app}", "/dev/zero")


def channel_of(app):
    return next((s["channel"] for s in call("get_state")["streams"] if s["app"] == app), None)


def sound_server(tries=3):
    """Start PipeWire, WirePlumber and pipewire-pulse; returns the last one.

    A slow machine can miss a start, so it tries again, and says why.
    """
    for n in range(1, tries + 1):
        path = f"{HOME}/sound-{n}.log"
        with open(path, "w") as f:
            def run(name):
                return start(name, stdout=f, stderr=f)

            servers = [run("pipewire")]
            # The socket file shows up before it takes connections, and
            # WirePlumber gives up if it cannot connect.
            ready = wait("pipewire", lambda: out("pw-cli", "info", "0"), 10)
            if ready:
                servers += [run("wireplumber"), run("pipewire-pulse")]
                ready = wait("the other two", lambda: out("pactl", "get-default-sink")
                             and "wireplumber" in out("pw-cli", "ls", "Client").lower(), 15)
        if ready:
            return servers[-1]
        state = ", ".join(f"{p.args[0]} {'running' if p.poll() is None else f'exit {p.poll()}'}"
                          for p in servers)
        print(f"setup: sound server not ready, try {n} of {tries} ({state})", flush=True)
        with open(path) as f:
            print(f.read()[-2000:], flush=True)
        for p in reversed(servers):
            p.kill()
            p.wait()
    sys.exit("setup failed: sound server")


def service():
    p = start(f"{BIN}/sintoniad", stderr=log)
    need("service up", lambda: call("get_state")["mic_running"] and len(call("get_state")["channels"]) == 4)
    return p


def stop(p):
    p.terminate()
    p.wait(20)


log = open(f"{HOME}/sintoniad.log", "w+")
try:
    conf = f"{HOME}/.config/wireplumber/wireplumber.conf.d"
    os.makedirs(conf)
    with open(f"{conf}/no-hardware.conf", "w") as f:
        f.write("wireplumber.profiles = { main = { hardware.audio = disabled "
                "hardware.bluetooth = disabled hardware.video-capture = disabled } }\n")
    pulse = sound_server()
    node(f"alsa_output.{HEADSET}.analog-stereo", "Audio/Sink")
    node(f"alsa_input.{HEADSET}.mono-fallback", "Audio/Source/Virtual")
    node("other_mic", "Audio/Source/Virtual")
    default_source = lambda: out("pactl", "get-default-source")
    daemon = service()

    # A saved setting is there right after the reply.
    seen = 0
    for v in (1, 2, 3, 0, 1):
        s = {"setting": "sidetone", "value": v}
        call("set", setting=s)
        seen += s in call("get_state")["settings"]
    check("headset setting visible right after it is set", seen == 5)

    # Changing one value keeps the others.
    call("set_app", app={"low_battery_percent": 30})
    call("set_app", app={"notify_charged": False})
    app = call("get_state")["app"]
    check("app settings: one change keeps the others",
          app["low_battery_percent"] == 30 and not app["notify_charged"])
    call("set_stream", stream={"enabled": True})
    call("set_stream", stream={"chat": {"volume": 40}})
    call("set_stream", stream={"chat": {"mute": True}})
    st = call("get_state")
    check("stream mix: one change keeps the others",
          st["stream"]["enabled"] and st["stream_running"] and st["stream"]["chat"] == {"volume": 40, "mute": True})
    call("set_mic", mic={"gain_db": 6.0})
    call("set_mic", mic={"high_pass": False})
    mic = call("get_state")["mic"]
    check("mic: one change keeps the others", mic["gain_db"] == 6.0 and not mic["high_pass"])

    # Surround rebuilds Game and keeps all four channels.
    if call("get_state")["surround_available"]:
        on = call("set_surround", on=True)
        check("surround on keeps the four channels",
              on["result"] == "ok" and len(call("get_state")["channels"]) == 4)
        call("set_surround", on=False)
    else:
        print("skip  surround (no libmysofa)")

    # Routing survives a restart of the sound server.
    call("add_route", pattern="toca-", channel="chat")
    # Several: moves used to be undone about 1 time in 3.
    routed = 0
    for i in range(12):
        p = play(f"toca-{i}")
        routed += wait("", lambda: channel_of(f"toca-{i}") == "chat", 3)
        p.kill()
        p.wait()
    check(f"new apps are routed ({routed} of 12)", routed == 12)
    pulse.terminate()
    pulse.wait(10)
    pulse = start("pipewire-pulse")
    need("pipewire-pulse again", lambda: out("pactl", "get-default-sink"))
    time.sleep(3)
    need("channels again", lambda: len(call("get_state")["channels"]) == 4)
    play("toca-depois")
    check("new app is routed after pipewire-pulse restarts",
          wait("", lambda: channel_of("toca-depois") == "chat", 8))

    # The window: an EQ edit stays on its channel.
    if not GUI_TEST:
        sys.exit("setup failed: window test not built")
    if os.environ.get("WAYLAND_DISPLAY") or os.environ.get("DISPLAY"):
        # One process each: GTK stays on the thread that started it.
        tests = {
            "an_edit_stays_on_its_channel": "window: an EQ edit stays on its channel",
            "theme_language_and_service_status": "window: theme, language and service status",
        }
        runs = {t: subprocess.Popen([GUI_TEST, "--ignored", t], stdout=subprocess.PIPE,
                                    stderr=subprocess.STDOUT, text=True) for t in tests}
        for t, p in runs.items():
            text = p.communicate(timeout=60)[0]
            check(tests[t], p.returncode == 0 and "1 passed" in text)
            if p.returncode:
                print(text[-2000:])
    else:
        print("skip  window test (no display)")

    # The default input: ours is given back, the user's own choice is kept.
    need("Sintonia Mic is the default", lambda: default_source() == "sintonia_mic")
    stop(daemon)
    check("stopping gives the default input back", wait("", lambda: default_source().startswith("alsa_input."), 5))
    daemon = service()
    call("set_app", app={"make_default_input": False})
    out("pactl", "set-default-source", "other_mic")
    need("other mic is the default", lambda: default_source() == "other_mic")
    stop(daemon)
    time.sleep(1)
    check("stopping keeps a mic the user chose", default_source() == "other_mic")
finally:
    for p in reversed(procs):
        if p.poll() is None:
            p.kill()
    if failures or sys.exc_info()[0]:
        log.seek(0)
        print("--- service log\n" + log.read()[-3000:])
sys.exit(f"{len(failures)} failed" if failures else 0)
