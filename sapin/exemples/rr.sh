#!/bin/sh
# Contrôle du round robin en arrière-plan : ./rr.sh start|stop|restart|status
PY="$HOME/exemple-project/.venv/bin/python"
SCRIPT="$HOME/round_robin.py"
PIDF="$HOME/round_robin.pid"
LOG="$HOME/round_robin.log"

running() { [ -f "$PIDF" ] && kill -0 "$(cat "$PIDF")" 2>/dev/null; }

stop() {
    if running; then
        pid=$(cat "$PIDF"); kill -TERM "$pid"
        i=0; while kill -0 "$pid" 2>/dev/null && [ $i -lt 10 ]; do sleep 0.5; i=$((i+1)); done
        echo "Arrêté (pid $pid)"
    else
        echo "Pas en marche"
    fi
    rm -f "$PIDF"
}

start() {
    if running; then echo "Déjà en marche (pid $(cat "$PIDF"))"; return; fi
    shift_args="$*"
    nohup "$PY" "$SCRIPT" $shift_args > "$LOG" 2>&1 < /dev/null &
    echo $! > "$PIDF"
    sleep 2
    if running; then echo "Démarré (pid $(cat "$PIDF"))"; else echo "Échec :"; cat "$LOG"; rm -f "$PIDF"; fi
}

cmd="$1"; [ $# -gt 0 ] && shift
case "$cmd" in
    start) start "$@" ;;
    stop) stop ;;
    restart) stop; start "$@" ;;
    status) if running; then echo "En marche (pid $(cat "$PIDF"))"; else echo "Arrêté"; fi ;;
    *) echo "Usage : $0 start|stop|restart|status [options round_robin]" ;;
esac
