"""NEXUS 1.1 Frame Doctor: offline CSV diagnostics, Python 3 stdlib only.
GPU timestamp results arrive late; counters overlap and are not causal proof.
"""
import argparse, csv, json, math, statistics
from benchmark import summarize

def num(row, key):
    try:
        x = float(row.get(key, ""))
        return x if math.isfinite(x) and x >= 0 else None
    except (TypeError, ValueError):
        return None

def diagnose(path, start=0, end=None):
    valid = []
    with open(path, newline="", encoding="utf-8-sig") as f:
        for row in csv.DictReader(f):
            t, ms, status = (num(row, k) for k in ("elapsed_ms", "frame_ms", "present_status"))
            if t is None or ms is None or ms <= 0 or status not in (0, 1):
                continue
            if t / 1000 < start or (end is not None and t / 1000 > end):
                continue
            valid.append(row)
    if not valid:
        raise ValueError("No valid gameplay frames in selected interval")
    slow = [r for r in valid if num(r, "frame_ms") > 50]
    def stats(rows, key):
        xs = [x for r in rows if (x := num(r, key)) is not None]
        if not xs: return None
        return {"samples":len(xs),"mean":round(statistics.mean(xs),2),"min":round(min(xs),2),"max":round(max(xs),2)}
    counters = ["waited_card_ms", "copyback_ms", "prep_ms", "pipe_wait_ms", "tex_pass_ms", "tex_due", "tex_held_now", "shader_misses", "dropped"]
    gauges = ["vram_used_mb", "vram_budget_mb", "shared_used_mb", "sys_avail_phys_mb", "sys_commit_left_mb", "proc_ws_mb"]
    slow_rows = sorted(slow, key=lambda r: num(r,"frame_ms"), reverse=True)[:10]
    top = [{k:num(r,k) for k in ["elapsed_ms","frame_ms","waited_card_ms","copyback_ms","pipe_wait_ms","tex_pass_ms","tex_due","shader_misses","dropped"]} for r in slow_rows]
    gpu = {k:stats(valid,k) for k in ["card_lists_ms","card_sync_ms","card_check_ms"]}
    return {"performance":summarize(path,start,end),"slow_frames_over_50ms":len(slow),
        "all_frames_counters":{k:stats(valid,k) for k in counters},
        "slow_frames_counters":{k:stats(slow,k) for k in counters},
        "memory_gauges":{k:stats(valid,k) for k in gauges},
        "delayed_gpu_timestamp_counters":gpu,"top_slow_frames":top,
        "notes":["Counters can overlap; do not sum CPU wait/prep/copyback times.",
                 "GPU timestamps are booked about one second late; compare long windows, not individual frames.",
                 "Sparse gauges are sampled intermittently; null means unavailable.",
                 "Compare the same unpaused gameplay route with warmed cache and identical settings. Correlation is not causation."]}

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("csv",nargs="+");p.add_argument("--start",type=float,default=0);p.add_argument("--end",type=float);a=p.parse_args()
    if a.start<0 or (a.end is not None and a.end<=a.start): p.error("Invalid interval")
    for f in a.csv:
        print(f);print(json.dumps(diagnose(f,a.start,a.end),indent=2))
if __name__=="__main__": main()
