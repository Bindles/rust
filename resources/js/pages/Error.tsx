interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <div className="flex min-h-screen items-center justify-center bg-white px-6 text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
            <main className="flex items-center gap-4 text-[#706f6c] dark:text-[#A1A09A]">
                <span className="border-r border-[#1b1b18]/10 pr-4 text-lg font-medium text-[#1b1b18] dark:border-[#3E3E3A] dark:text-[#EDEDEC]">
                    {error.status}
                </span>
                <p className="text-sm">{error.message}</p>
            </main>
        </div>
    );
}
