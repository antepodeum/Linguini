export interface Measurement {
  id: string;
  mode: string;
  version: string | null;
  values: (number[] | null)[];
  unavailable?: boolean;
  failed?: boolean;
  noisy?: string[];
}

export type Report = {
  host: string;
  date: string;
  commit: string;
  runtime: string;
  vite?: string;
  chromium: string;
  rows: Measurement[];
} & ({ ssr?: false; componentCount: number } | { ssr: true });

export function reports(initial: Report, urls: Record<string, string>, request = fetch) {
  const pending = new Map<string, Promise<Report>>();

  async function load(host: string) {
    const url = urls['/benchmark/' + host + '.json'];
    if (!url) throw new Error('Unknown benchmark ' + host);
    const response = await request(url);
    if (!response.ok) throw new Error('Benchmark unavailable ' + response.status);
    const data: Report = await response.json();
    if (data.host !== host || data.commit !== initial.commit || !Array.isArray(data.rows)) {
      throw new Error('Unexpected benchmark report for ' + host);
    }
    return data;
  }

  return (host: string) => {
    if (host === initial.host) return initial;
    const cached = pending.get(host);
    if (cached) return cached;
    const result = load(host).catch(error => {
      pending.delete(host);
      throw error;
    });
    pending.set(host, result);
    return result;
  };
}

export function compare(report: Report, mode: string, metric: number) {
  const competitors = report.rows.filter(row => row.mode === mode && row.id !== 'base');
  const score = (row: Measurement) => row.values[metric]?.[0] ?? Infinity;
  const excluded = (row: Measurement) => !!(row.failed || row.unavailable);
  const verified = competitors.filter(row => !excluded(row));
  const rows = competitors.toSorted((a, b) =>
    Number(excluded(a)) - Number(excluded(b)) || score(a) - score(b)
  ).concat(report.rows.filter(row => row.id === 'base'));
  const lowest = competitors[0]?.values.map((_, i) => {
    const scores = verified.flatMap(row => row.values[i]?.slice(0, 1) ?? []);
    return scores.length > 1 ? Math.min(...scores) : undefined;
  });
  return {
    rows,
    ranked: lowest?.map(value => value != null) ?? [],
    wins(row: Measurement, i: number) {
      return lowest?.[i] != null && verified.includes(row) && row.values[i]?.[0] === lowest[i];
    }
  };
}
