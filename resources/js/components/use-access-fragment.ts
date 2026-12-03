import { useEffect, useState } from 'react';

export function useAccessFragment() {
    const [secret, setSecret] = useState('');
    useEffect(() => {
        const fragment = window.location.hash.slice(1);
        window.history.replaceState(window.history.state, '', window.location.pathname + window.location.search);
        setSecret(fragment);
    }, []);
    return [secret, setSecret] as const;
}
