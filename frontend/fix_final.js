const fs = require('fs');

const code = `
  return (
    <div className="flex flex-col h-screen w-full overflow-hidden text-black font-serif">
      <header className="h-14 p-4 flex justify-between items-center z-10">
        <div className="flex items-center gap-2">
          <button className="w-8 h-8 rounded-full bg-white/50 backdrop-blur-md flex justify-center items-center hover:bg-white/80 transition-colors border border-white/20 shadow-sm">
            <Plus size={16} className="text-gray-600" />
          </button>
        </div>
        <div className="flex items-center gap-2">
          <div className="px-3 py-1.5 rounded-full bg-white/50 backdrop-blur-md text-xs text-gray-700 font-medium border border-white/20 shadow-sm">
            {modelLabel || 'System'}
          </div>
          <button className="w-8 h-8 rounded-full bg-white/50 backdrop-blur-md flex justify-center items-center hover:bg-white/80 transition-colors border border-white/20 shadow-sm">
            <PanelRight size={16} className="text-gray-600" />
          </button>
        </div>
      </header>

      <div className="flex-1 overflow-y-auto p-4 space-y-6"
        style={{
          WebkitMaskImage: '-webkit-radial-gradient(white, black)'
        }}
      >
        {messages.map((msg, i) => (
          <div key={msg.id || i} className={\`\${msg.role === 'user' ? 'last:mb-2 flex-col items-end' : 'flex col'} max-w-[90%]\`}>
            <div className={\`\${msg.role === 'user' ? 'bg-[#3F3F3F] text-white rounded-tr-[8px]' : 'mt-1 text-gray-800'} py-2 px-4\`}>
              <ReactMarkdown remarkPlugins={[remarkGfm]}>{msg.content}</ReactMarkdown>
            </div>
          </div>
        ))}
        {isStreaming && (
          <div>
            <span className="inline-block w-2 h-2 bg-gray-400 rounded-full animate-pulse mt-2"></span>
          </div>
        )}
        <div ref={messagesEndRef} />
      </div>

      <div className="p-4 bottom-0 w-full z-20">
        <div className="relative bg-white/70 backdrop-blur-md rounded-3xl shadow-sm border border-white/30">
          <textarea
            ref={inputRef}
            value={inputText}
            onChange={(e) => setInputText(e.target.value)}
            onKeyDown={handleKeyDown}
            placeholder="Ask me anything..."
            rows={1}
            className="w-full bg-transparent resize-none outline-none py-3 pl-4 pr-11 text-sm text-gray-800 placeholder-gray-400"
          />
          <button
            onClick={handleSend}
            disabled={!inputText.trim() || isStreaming}
            className="absolute right-1.5 top-1.5 p-1.5 bg-black text-white rounded-full hover:bg-gray-800 disabled:opacity-50 transition-colors"
          >
            <ArrowUp size={16} strokeWidth={3} />
          </button>
        </div>
      </div>
    </div>
  )
}
`;

fs.writeFileSync('/Users/kirinau/Documents/StellaFluxStudio/SmartTODO/frontend/app/assistant/page.tsx', 
  fs.readFileSync('/Users/kirinau/Documents/StellaFluxStudio/SmartTODO/frontend/app/assistant/page.tsx', 'utf8').split('return (')[0] + code
);
