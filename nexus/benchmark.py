"""NEXUS CSV benchmark analysis. Python 3, standard library only."""
import argparse,csv,json,math,statistics

def summarize(path,start,end):
    frames=[]; lost=0; failures=0; considered=0
    with open(path,newline="",encoding="utf-8-sig") as stream:
        reader=csv.DictReader(stream)
        if not {"elapsed_ms","frame_ms","present_status","rows_lost"}.issubset(reader.fieldnames or []):
            raise ValueError("Expected Darner DARNER_BENCH_CSV columns")
        for row in reader:
            try:
                sec=float(row["elapsed_ms"])/1000; ms=float(row["frame_ms"])
                status=int(row["present_status"]); missing=int(row["rows_lost"] or 0)
            except (ValueError,TypeError): continue
            if sec<start or (end is not None and sec>end): continue
            considered+=1; lost+=missing
            if status not in (0,1): failures+=1; continue
            if math.isfinite(ms) and ms>0: frames.append(ms)
    if not frames: raise ValueError("No valid frames in selected window")
    s=sorted(frames); n=len(s); k=max(1,math.ceil(n*.01))
    p99=s[max(0,math.ceil(n*.99)-1)]
    return {"samples":n,"rows_considered":considered,"failed_or_status_presents":failures,"rows_lost":lost,
        "average_fps":round(1000/statistics.mean(s),2),"one_percent_low_fps_mean_slowest":round(1000/statistics.mean(s[-k:]),2),
        "p99_ms":round(p99,2),"max_ms":round(s[-1],2),"over_50ms_pct":round(100*sum(x>50 for x in s)/n,2),
        "over_100ms_count":sum(x>100 for x in s)}

def main():
    p=argparse.ArgumentParser();p.add_argument("csv",nargs="+");p.add_argument("--start",type=float,default=0);p.add_argument("--end",type=float);a=p.parse_args()
    if a.start<0 or (a.end is not None and a.end<=a.start): p.error("Invalid interval")
    for f in a.csv:
        print(f);print(json.dumps(summarize(f,a.start,a.end),indent=2))
if __name__=="__main__": main()
