# perwheel
中奖结果、奖池配置完全由 Percolator 风险引擎确定，链上合约调用 Percolator 服务 API 获取开奖、风控概率分配，确保公平性和灵活风险管理。  

The winning results and prize pool configuration are completely determined by the Percolator risk engine.   
On chain contracts call the Percolator service API to obtain the winning and risk control probability allocation, ensuring fairness and flexible risk management.      

 
风控（percolator参数）的管理建议  
奖池、概率参数、插槽规则配置均在 percolator config 中管理，灵活调整。  
插槽参数、用户输入全部透明上链，方便审计。  
proof（比如merkle hash/签名/参数快照）可在合约层做基本校验，诚信度更高。  

Management suggestions for risk control (percolator parameters)  
The prize pool, probability parameters, and slot rule configurations are all managed and flexibly adjusted in percolator config.  
All slot parameters and user inputs are transparently uploaded to the chain for easy auditing.  
Proof (such as Merkle hash/signature/parameter snapshot) can perform basic verification at the contract layer, resulting in higher integrity.  
