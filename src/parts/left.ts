import { useEffect, useState } from "react";

const second = 1000;
const leftTo = (until: number) => Math.max(0, Math.ceil((until - Date.now()) / second));

/** The seconds that are left until a moment. */
export function useLeft(until = 0) {
  const [left, setLeft] = useState(() => leftTo(until));
  useEffect(() => {
    setLeft(leftTo(until));
    if (leftTo(until) === 0) return;
    const timer = setInterval(() => {
      const now = leftTo(until);
      setLeft(now);
      if (now === 0) clearInterval(timer);
    }, second);
    return () => clearInterval(timer);
  }, [until]);
  return left;
}
